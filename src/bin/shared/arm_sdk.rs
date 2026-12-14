//! 手臂 SDK（`rt/arm_sdk`）示例的共用流程，对应上游各机型 `*_arm_sdk_dds_example.cpp`。
//!
//! 上游把「读当前关节角 → 平滑到初始位姿 → 抬臂 → 落臂 → 权重归零」写成五段循环，
//! 这里抽成一份实现：机型差异只有关节下标、目标位姿、增益表、权重关节，
//! 以及指令消息是 `unitree_hg` 还是 `unitree_go` 的 `LowCmd`。

#![allow(dead_code)]

use std::io;
use std::time::Duration;
use unitree_sdk2::Result;
use unitree_sdk2::protocol::idl::go2;
use unitree_sdk2::protocol::idl::hg;
use unitree_sdk2::robot::low_level::MessagePublisher;
use unitree_sdk2::robot::low_level::StateSubscription;
use unitree_sdk2::transport::ChannelFactory;
use unitree_sdk2::transport::DdsType;

/// 控制周期 20 ms、关节速度上限 0.5 rad/s、权重爬升速率 0.2/s，与上游一致。
const CONTROL_DT: f32 = 0.02;
const MAX_JOINT_VELOCITY: f32 = 0.5;
const WEIGHT_RATE: f32 = 0.2;

/// 一台机型的抬臂计划。
pub struct Plan<'a> {
    /// 受控关节在 `LowState.motor_state` 中的下标。
    pub joints: &'a [usize],
    /// 收臂位姿。
    pub init_pos: &'a [f32],
    /// 抬臂目标位姿。
    pub target_pos: &'a [f32],
    /// 每个关节的刚度，长度与 `joints` 一致。
    pub kp: &'a [f32],
    /// 每个关节的阻尼，长度与 `joints` 一致。
    pub kd: &'a [f32],
}

/// 等待回车，用于“确认机器人已悬挂、周围安全”这类人工确认步骤。
pub async fn wait_enter(prompt: &str) {
    println!("{prompt}");
    let _ = tokio::task::spawn_blocking(|| {
        let mut line = String::new();
        io::stdin().read_line(&mut line)
    })
    .await;
}

/// `unitree_hg` 机型（G1、H2、R1 等）的手臂 SDK 流程，`weight_joint` 是权重关节下标。
pub async fn run_hg(factory: &ChannelFactory, plan: &Plan<'_>, weight_joint: usize) -> Result<()> {
    let publisher = MessagePublisher::new(factory, "rt/arm_sdk", hg::LowCmd::default()).await?;
    execute(
        plan,
        publisher,
        move |message: &mut hg::LowCmd, weight| message.motor_cmd[weight_joint].q = weight,
        |message: &mut hg::LowCmd, joint, q, dq, kp, kd| {
            let command = &mut message.motor_cmd[joint];
            command.q = q;
            command.dq = dq;
            command.kp = kp;
            command.kd = kd;
            command.tau = 0.0;
        },
        factory,
    )
    .await
}

/// `unitree_go` 机型（H1 一代）的手臂 SDK 流程。
pub async fn run_go(factory: &ChannelFactory, plan: &Plan<'_>, weight_joint: usize) -> Result<()> {
    let publisher = MessagePublisher::new(factory, "rt/arm_sdk", go2::LowCmd::default()).await?;
    execute(
        plan,
        publisher,
        move |message: &mut go2::LowCmd, weight| message.motor_cmd[weight_joint].q = weight,
        |message: &mut go2::LowCmd, joint, q, dq, kp, kd| {
            let command = &mut message.motor_cmd[joint];
            command.q = q;
            command.dq = dq;
            command.kp = kp;
            command.kd = kd;
            command.tau = 0.0;
        },
        factory,
    )
    .await
}

async fn execute<M, SetWeight, WriteJoint>(
    plan: &Plan<'_>,
    mut publisher: MessagePublisher<M>,
    set_weight: SetWeight,
    write_joint: WriteJoint,
    factory: &ChannelFactory,
) -> Result<()>
where
    M: DdsType + Default + Clone + Send + Sync,
    SetWeight: Fn(&mut M, f32),
    WriteJoint: Fn(&mut M, usize, f32, f32, f32, f32),
{
    debug_assert_eq!(plan.joints.len(), plan.init_pos.len());
    debug_assert_eq!(plan.joints.len(), plan.target_pos.len());
    debug_assert_eq!(plan.joints.len(), plan.kp.len());
    debug_assert_eq!(plan.joints.len(), plan.kd.len());

    let mut state = StateSubscription::new(factory, "rt/lowstate", hg::LowState::default()).await?;
    state.wait_for_connection().await?;

    wait_enter("Press ENTER to init arms ...").await;

    let state_message = state.message();
    let mut current_pos = Vec::with_capacity(plan.joints.len());
    for joint in plan.joints {
        current_pos.push(state_message.motor_state[*joint].q);
    }
    println!("Current joint position: {current_pos:?}");

    // 第一段：把权重拉满，同时把关节角从当前值平滑插值到 init_pos。
    let init_steps = (2.0 / CONTROL_DT) as usize;
    for step in 0..init_steps {
        let phase = step as f32 / init_steps as f32;
        set_weight(&mut publisher.message, 1.0);
        for (offset, joint) in plan.joints.iter().enumerate() {
            let q = plan.init_pos[offset] * phase + current_pos[offset] * (1.0 - phase);
            write_joint(
                &mut publisher.message,
                *joint,
                q,
                0.0,
                plan.kp[offset],
                plan.kd[offset],
            );
        }
        publisher.publish().await?;
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    wait_enter("Press ENTER to start arm ctrl ...").await;
    println!("Start arm ctrl!");

    // 第二段与第三段：以固定关节速度上限逼近 target_pos，再回到 init_pos。
    let mut desired = vec![0.0_f32; plan.joints.len()];
    let max_delta = MAX_JOINT_VELOCITY * CONTROL_DT;
    for destination in [plan.target_pos, plan.init_pos] {
        let steps = (5.0 / CONTROL_DT) as usize;
        for _ in 0..steps {
            for offset in 0..plan.joints.len() {
                desired[offset] +=
                    (destination[offset] - desired[offset]).clamp(-max_delta, max_delta);
            }
            for (offset, joint) in plan.joints.iter().enumerate() {
                write_joint(
                    &mut publisher.message,
                    *joint,
                    desired[offset],
                    0.0,
                    plan.kp[offset],
                    plan.kd[offset],
                );
            }
            publisher.publish().await?;
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }

    println!("Stoping arm ctrl ...");
    // 第四段：权重归零，把控制权还给运动服务。
    let stop_steps = (2.0 / CONTROL_DT) as usize;
    let delta_weight = WEIGHT_RATE * CONTROL_DT;
    let mut weight = 1.0_f32;
    for _ in 0..stop_steps {
        weight = (weight - delta_weight).clamp(0.0, 1.0);
        set_weight(&mut publisher.message, weight);
        publisher.publish().await?;
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    set_weight(&mut publisher.message, 0.0);
    publisher.publish().await?;
    println!("Done!");

    publisher.close().await?;
    state.close().await
}
