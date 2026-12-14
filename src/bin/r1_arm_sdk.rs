//! 对应 `example/r1/high_level/r1_arm_sdk_dds_example.cpp`：通过 `rt/arm_sdk` 直接驱动 R1 上肢。
//!
//! 流程与上游 `ArmController` 一致：
//! 1. `enable`：把 `mode_pr` 权重拉到 1.0，并用当前实测位置初始化 13 个关节指令，
//!    避免接管瞬间跳变；
//! 2. `movej`：按最大关节速度 1 rad/s 推算时长，10 ms 一拍线性插值到目标位姿；
//! 3. `release`：1 秒内把权重线性降回 0，交还控制权。
//!
//! 目标位姿：左臂 `0, 1.57, 0, 1.57, 0`，右臂 `0, -1.57, 0, -1.57, 0`，
//! 腰 yaw `0`，头 `pitch=0 / yaw=1.0`。
//!
//! 用法：`cargo run --features r1 --bin r1_arm_sdk`

use std::time::Duration;
use unitree_sdk2::Result;
use unitree_sdk2::protocol::idl::hg;
use unitree_sdk2::robot::low_level::StateSubscription;
use unitree_sdk2::robot::r1::low_level::ArmSdk;
use unitree_sdk2::transport::ChannelFactory;

/// `ArmSdk::JOINTS` 顺序下的增益：左臂 5 + 右臂 5 + 腰 yaw + 头 pitch/yaw。
const KP: [f32; 13] = [
    50.0, 50.0, 40.0, 40.0, 30.0, 50.0, 50.0, 40.0, 40.0, 30.0, 50.0, 15.0, 15.0,
];

const KD: [f32; 13] = [
    2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 3.0, 1.0, 1.0,
];

const TARGET: [f32; 13] = [
    0.0, 1.57, 0.0, 1.57, 0.0, 0.0, -1.57, 0.0, -1.57, 0.0, 0.0, 0.0, 1.0,
];

/// 关节最大速度（rad/s），决定整段运动的时长。
const MAX_VEL: f32 = 1.0;

#[tokio::main]
async fn main() -> Result<()> {
    println!("Waiting for connection to lowstate...");

    let factory = ChannelFactory::new(0).await?;
    let mut armsdk = ArmSdk::new(&factory).await?;
    let mut state =
        StateSubscription::new(&factory, "rt/lowstate", hg::LowState::default()).await?;
    state.wait_for_connection().await?;
    println!("Connected to robot!");

    enable(&mut armsdk, &state).await?;
    move_j(&mut armsdk, &state, &TARGET).await?;
    release(&mut armsdk, Duration::from_secs(1)).await?;

    factory.close().await
}

/// 接管上肢：权重升到 1.0，指令初值取当前实测角度。
async fn enable(armsdk: &mut ArmSdk, state: &StateSubscription<hg::LowState>) -> Result<()> {
    armsdk.set_weight(1.0);

    let low_state = state.message();
    for (offset, joint) in ArmSdk::JOINTS.iter().enumerate() {
        let joint = *joint as usize;
        let command = &mut armsdk.publisher.message.motor_cmd[joint];
        command.q = low_state.motor_state[joint].q;
        command.kp = KP[offset];
        command.kd = KD[offset];
        command.dq = 0.0;
        command.tau = 0.0;
    }

    armsdk.publish().await
}

/// 线性插值到目标位姿，10 ms 一拍（与上游一致的 ~100 Hz）。
async fn move_j(
    armsdk: &mut ArmSdk,
    state: &StateSubscription<hg::LowState>,
    target: &[f32; 13],
) -> Result<()> {
    let low_state = state.message();
    let mut current = [0.0_f32; 13];
    for (offset, joint) in ArmSdk::JOINTS.iter().enumerate() {
        current[offset] = low_state.motor_state[*joint as usize].q;
    }

    // 时长由行程最大的关节决定。
    let distance = target
        .iter()
        .zip(current.iter())
        .map(|(target, current)| (target - current).abs())
        .fold(0.0_f32, f32::max);
    let duration = distance / MAX_VEL;

    let mut elapsed = 0.0_f32;
    while elapsed < duration {
        let ratio = elapsed / duration;
        for (offset, joint) in ArmSdk::JOINTS.iter().enumerate() {
            let q = current[offset] + (target[offset] - current[offset]) * ratio;
            armsdk.publisher.message.motor_cmd[*joint as usize].q = q;
        }
        armsdk.publish().await?;
        tokio::time::sleep(Duration::from_millis(10)).await;
        elapsed += 0.01;
    }

    Ok(())
}

/// 1 秒内把权重线性降回 0，随后交还控制权。
async fn release(armsdk: &mut ArmSdk, duration: Duration) -> Result<()> {
    let ticks = (duration.as_secs_f32() / 0.01).ceil() as u32;
    for tick in 1..=ticks {
        let ratio = 1.0 - tick as f32 / ticks as f32;
        armsdk.set_weight(ratio.clamp(0.0, 1.0));
        armsdk.publish().await?;
        tokio::time::sleep(Duration::from_millis(10)).await;
    }

    armsdk.set_weight(0.0);
    armsdk.publish().await
}
