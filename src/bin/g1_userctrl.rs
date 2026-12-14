//! 对应 `example/g1/high_level/g1_userctrl_dds_example.cpp`：切换到用户控制，直接下发全身关节指令。
//!
//! 前提条件是机器人处于 PASSIVE（fsm_id 为 1）状态，否则直接退出，
//! 避免在行走状态下抢占控制权。结束时切回内部控制的上一状态。
//! 运行前请把机器人悬挂固定。
//!
//! 用法：`cargo run --features g1 --bin g1_userctrl`

use unitree_sdk2::Result;
use unitree_sdk2::protocol::idl::hg;
use unitree_sdk2::robot::g1::loco::InternalFsmMode;
use unitree_sdk2::robot::g1::loco::LocoClient;
use unitree_sdk2::robot::low_level::MessagePublisher;
use unitree_sdk2::robot::low_level::StateSubscription;
use unitree_sdk2::transport::ChannelFactory;

#[path = "shared/arm_sdk.rs"]
mod arm_sdk;

const CONTROL_DT_MS: u64 = 20;
const MAX_JOINT_VELOCITY: f32 = 0.5;
const KP: f32 = 60.0;
const KD: f32 = 1.5;
/// 用户控制覆盖前 29 个关节（双腿 12 + 腰 3 + 双臂 14）。
const JOINT_COUNT: usize = 29;

#[tokio::main]
async fn main() -> Result<()> {
    let factory = ChannelFactory::new(0).await?;

    let mut publisher =
        MessagePublisher::new(&factory, "rt/user_lowcmd", hg::LowCmd::default()).await?;
    let mut state =
        StateSubscription::new(&factory, "rt/lowstate", hg::LowState::default()).await?;

    let client = LocoClient::connect(&factory).await?;
    client
        .transport()
        .set_timeout(std::time::Duration::from_secs(5));
    let fsm_id = client.get_fsm_id().await?;
    if fsm_id != 1 {
        println!("Current fsm is not PASSIVE, exitting ...");
        factory.close().await?;
        return Ok(());
    }

    let init_pos: [f32; JOINT_COUNT] = [
        -0.1, 0.0, 0.0, 0.3, -0.2, 0.0, -0.1, 0.0, 0.0, 0.3, -0.2, 0.0, 0.0, 0.0, 0.0, 0.2, 0.2,
        0.0, 0.9, 0.0, 0.0, 0.0, 0.2, -0.2, 0.0, 0.9, 0.0, 0.0, 0.0,
    ];
    let target_pos: [f32; JOINT_COUNT] = [
        -1.0, 0.0, 0.0, 1.5, 0.2, 0.0, -1.0, 0.0, 0.0, 1.5, 0.2, 0.0, 0.0, 0.0, 0.0, 0.0, 0.2, 0.0,
        0.0, 0.0, 0.0, 0.0, 0.0, -0.2, 0.0, 0.0, 0.0, 0.0, 0.0,
    ];

    state.wait_for_connection().await?;
    arm_sdk::wait_enter("Press ENTER to init user control ...").await;

    // 先以零刚度接管，避免切换瞬间关节被拉向零位。
    for command in publisher.message.motor_cmd.iter_mut().take(JOINT_COUNT) {
        command.q = 0.0;
        command.dq = 0.0;
        command.kp = 0.0;
        command.kd = KD;
        command.tau = 0.0;
    }
    publisher.publish().await?;
    client.switch_to_user_ctrl().await?;

    let state_message = state.message();
    let mut current_pos = [0.0_f32; JOINT_COUNT];
    for (joint, value) in current_pos.iter_mut().enumerate() {
        *value = state_message.motor_state[joint].q;
    }
    println!("Current joint position: {current_pos:?}");

    // 第一段：2 秒内把关节角从当前值插值到 init_pos。
    println!("Initailizing motors ...");
    let init_steps = 100;
    for step in 0..init_steps {
        let phase = step as f32 / init_steps as f32;
        if step % 10 == 0 {
            println!("Phase: {phase}");
        }
        for joint in 0..JOINT_COUNT {
            let command = &mut publisher.message.motor_cmd[joint];
            command.q = init_pos[joint] * phase + current_pos[joint] * (1.0 - phase);
            command.dq = 0.0;
            command.kp = KP;
            command.kd = KD;
            command.tau = 0.0;
        }
        publisher.publish().await?;
        tokio::time::sleep(std::time::Duration::from_millis(CONTROL_DT_MS)).await;
    }
    println!("Done!");

    arm_sdk::wait_enter("Press ENTER to start user control ...").await;
    println!("Start user control!");

    // 第二段与第三段：以限速方式先去 target_pos，再回到 init_pos。
    let mut desired = current_pos;
    let max_delta = MAX_JOINT_VELOCITY * (CONTROL_DT_MS as f32 / 1000.0);
    for destination in [target_pos, init_pos] {
        let steps = 250;
        for _ in 0..steps {
            for joint in 0..JOINT_COUNT {
                desired[joint] +=
                    (destination[joint] - desired[joint]).clamp(-max_delta, max_delta);
            }
            for joint in 0..JOINT_COUNT {
                let command = &mut publisher.message.motor_cmd[joint];
                command.q = desired[joint];
                command.dq = 0.0;
                command.kp = KP;
                command.kd = KD;
                command.tau = 0.0;
            }
            publisher.publish().await?;
            tokio::time::sleep(std::time::Duration::from_millis(CONTROL_DT_MS)).await;
        }
    }

    println!("Stoping user control ...");
    client
        .switch_to_internal_ctrl(InternalFsmMode::Last)
        .await?;
    println!("Done!");

    publisher.close().await?;
    state.close().await?;
    factory.close().await
}
