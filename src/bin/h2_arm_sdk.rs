//! 对应 `example/h2/high_level/h2_arm_sdk_dds_example.cpp`：通过 `rt/arm_sdk` 驱动 H2 上肢。
//!
//! 与 R1 不同，H2 的 arm_sdk 权限由运动服务授权：先确认 fsm_id ∈ {4, 703}，
//! 再 `EnableArmSDK`，结束时 `DisableArmSDK`。权重关节是 31 号电机的 `q`（0~1）。
//!
//! 四个阶段（每阶段以实测位置为新起点混合，对应上游 `publish_joint_stage`）：
//! 1. 3 秒：手臂与头部回到零位；
//! 2. 6 秒：抬臂并抬头；
//! 3. 9 秒：回到零位；
//! 4. 权重 3 秒线性释放，随后关闭外部臂 SDK。
//!
//! 用法：`cargo run --features h2 --bin h2_arm_sdk`

use std::time::Duration;
use unitree_sdk2::Result;
use unitree_sdk2::protocol::idl::hg;
use unitree_sdk2::robot::h2::loco::LocoClient;
use unitree_sdk2::robot::low_level::MessagePublisher;
use unitree_sdk2::robot::low_level::StateSubscription;
use unitree_sdk2::transport::ChannelFactory;

/// 16 个上肢关节的 `LowState` 下标。
const UPPER_BODY_JOINTS: [usize; 16] = [
    15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30,
];

/// 权重关节：31 号电机的 `q` 表示接管比例。
const WEIGHT_JOINT: usize = 31;

const HEAD_PITCH: usize = 29;
const HEAD_YAW: usize = 30;

/// 控制周期 20 ms。
const CONTROL_DT: f32 = 0.02;

const SMALL_SHOULDER_ROLL: f32 = 20.0 * std::f32::consts::PI / 180.0;
const SMALL_ELBOW: f32 = 30.0 * std::f32::consts::PI / 180.0;
const SMALL_HEAD_YAW: f32 = 20.0 * std::f32::consts::PI / 180.0;
const SMALL_HEAD_PITCH: f32 = 15.0 * std::f32::consts::PI / 180.0;

#[tokio::main]
async fn main() -> Result<()> {
    println!("WARNING: Ensure there are no obstacles around the robot.");
    println!("Press ENTER to continue...");
    let mut input = String::new();
    let _ = std::io::stdin().read_line(&mut input);

    let factory = ChannelFactory::new(0).await?;

    let loco = LocoClient::connect(&factory).await?;
    loco.transport().set_timeout(Duration::from_secs(5));

    let fsm_id = loco.get_fsm_id().await?;
    if fsm_id != 4 && fsm_id != 703 {
        eprintln!(
            "Current FSM {fsm_id} does not accept rt/arm_sdk commands. Supported FSMs: 4, 703."
        );
        return Ok(());
    }

    loco.enable_arm_sdk().await?;

    let mut publisher =
        MessagePublisher::new(&factory, "rt/arm_sdk", hg::LowCmd::default()).await?;
    let mut state =
        StateSubscription::new(&factory, "rt/lowstate", hg::LowState::default()).await?;
    state.wait_for_connection().await?;

    // 目标位姿：左臂 roll/elbow、右臂取反，头部 pitch/yaw。
    let target_position: [f32; 16] = [
        0.0,
        SMALL_SHOULDER_ROLL,
        0.0,
        SMALL_ELBOW,
        0.0,
        0.0,
        0.0,
        0.0,
        -SMALL_SHOULDER_ROLL,
        0.0,
        SMALL_ELBOW,
        0.0,
        0.0,
        0.0,
        SMALL_HEAD_PITCH,
        SMALL_HEAD_YAW,
    ];

    println!("[Stage 1]: set arms and head to zero posture.");
    stage(&mut publisher, &state, &target_position, 3.0, 1).await?;
    println!("[Stage 2]: lift arms and move head.");
    stage(&mut publisher, &state, &target_position, 6.0, 2).await?;
    println!("[Stage 3]: set arms and head back to zero posture.");
    stage(&mut publisher, &state, &target_position, 9.0, 3).await?;

    // [Stage 4] 3 秒线性释放权重。
    println!("[Stage 4]: release arm_sdk.");
    let steps = (3.0 / CONTROL_DT) as u32;
    for step in 1..=steps {
        publisher.message.motor_cmd[WEIGHT_JOINT].q = 1.0 - step as f32 / steps as f32;
        publisher.publish().await?;
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    publisher.message.motor_cmd[WEIGHT_JOINT].q = 0.0;
    publisher.publish().await?;

    loco.disable_arm_sdk().await?;
    println!("Done!");

    factory.close().await
}

/// 一个阶段：每拍都以上一拍的实测位置为起点，按进度混合到目标位姿。
///
/// `stage == 1`（以及 3）时 `ratio` 只把实测位置往零位收敛，`stage == 2` 时才叠加目标位姿。
async fn stage(
    publisher: &mut MessagePublisher<hg::LowCmd>,
    state: &StateSubscription<hg::LowState>,
    target_position: &[f32; 16],
    duration: f32,
    stage: u32,
) -> Result<()> {
    let steps = (duration / CONTROL_DT) as u32;

    for step in 0..steps {
        let ratio = (step + 1) as f32 / steps as f32;
        let low_state = state.message();

        for (offset, joint) in UPPER_BODY_JOINTS.iter().enumerate() {
            let measured_q = low_state.motor_state[*joint].q;
            let mut q = (1.0 - ratio) * measured_q;
            if stage == 2 {
                q += ratio * target_position[offset];
            }
            set_joint_command(&mut publisher.message, *joint, q);
        }

        publisher.message.motor_cmd[WEIGHT_JOINT].q = 1.0;
        publisher.publish().await?;
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    Ok(())
}

fn set_joint_command(command: &mut hg::LowCmd, joint: usize, q: f32) {
    let motor = &mut command.motor_cmd[joint];
    motor.tau = 0.0;
    motor.q = q;
    motor.dq = 0.0;
    if joint == HEAD_PITCH || joint == HEAD_YAW {
        motor.kp = 30.0;
        motor.kd = 1.0;
    } else {
        motor.kp = 80.0;
        motor.kd = 1.5;
    }
}
