//! 低层踝关节摆动示例的共用实现，对应 `g1_ankle_swing_example.cpp`、
//! `h1_27dof_example.cpp`、`h2_ankle_swing_example.cpp`、`h2x_ankle_swing_example.cpp`、
//! `r1_ankle_swing_example.cpp`。
//!
//! 上游每个机型都复制了同一套「归零 → PR 摆动 → AB 摆动」的三段流程，
//! 差异只在关节表、增益表与踝关节编号；`mode_pr` 决定 A/B 两个电机按串联
//! （pitch/roll）还是并联（A/B）语义解释。
//!
//! 上游用两个自由运行线程（2 ms 写指令 + 2 ms 计算），这里合并成单异步循环。

#![allow(dead_code)]

#[path = "hg_low_level.rs"]
mod hg_low_level;

use hg_low_level::low_cmd_publisher;
use hg_low_level::low_state_subscription;

use std::time::Duration;
use unitree_sdk2::Result;
use unitree_sdk2::protocol::idl::hg;
#[cfg(feature = "g1")]
use unitree_sdk2::robot::g1::motion_switcher::MotionSwitcherClient;
#[cfg(all(feature = "h1", not(feature = "g1"), not(feature = "h2")))]
use unitree_sdk2::robot::h1::motion_switcher::MotionSwitcherClient;
#[cfg(all(feature = "h2", not(feature = "g1")))]
use unitree_sdk2::robot::h2::motion_switcher::MotionSwitcherClient;
use unitree_sdk2::robot::low_level::StateSubscription;
#[cfg(all(
    feature = "r1",
    not(feature = "g1"),
    not(feature = "h2"),
    not(feature = "h1")
))]
use unitree_sdk2::robot::r1::motion_switcher::MotionSwitcherClient;
use unitree_sdk2::transport::ChannelFactory;

const CONTROL_DT: f64 = 0.002;
const DURATION: f64 = 3.0;

/// 并联（A/B）模式下的关节与幅度。
pub struct Ab {
    pub left_a: usize,
    pub left_b: usize,
    pub right_a: usize,
    pub right_b: usize,
    pub a_amplitude: f64,
    pub b_amplitude: f64,
}

pub struct Spec<'a> {
    /// 每个电机在 `LowState.motor_state` 中的下标（R1 这类机型需要重映射）。
    pub hg_joints: &'a [usize],
    pub kp: &'a [f32],
    pub kd: &'a [f32],
    /// 串联（PR）模式下的踝关节下标，均为 `LowState` 中的下标。
    pub left_pitch: usize,
    pub left_roll: usize,
    pub right_pitch: usize,
    pub right_roll: usize,
    pub pitch_amplitude: f64,
    pub roll_amplitude: f64,
    /// 部分机型（H2、H2X）只做 PR 摆动，没有并联阶段。
    pub ab: Option<Ab>,
    /// 是否订阅并打印 `rt/secondary_imu` 的躯干姿态。
    pub torso_imu: bool,
}

pub async fn run(factory: &ChannelFactory, spec: &Spec<'_>) -> Result<()> {
    // 低层示例要求运动服务已释放占用，否则下发的指令会被忽略。
    let switcher = MotionSwitcherClient::connect(factory).await?;
    switcher.transport().set_timeout(Duration::from_secs(5));
    let mut mode = switcher.check_mode().await?;
    while !mode.name.is_empty() {
        if switcher.release_mode().await.is_err() {
            println!("Failed to switch to Release Mode");
        }
        tokio::time::sleep(Duration::from_secs(5)).await;
        mode = switcher.check_mode().await?;
    }

    let mut publisher = low_cmd_publisher(factory).await?;
    let mut state = low_state_subscription(factory).await?;
    let torso = if spec.torso_imu {
        Some(StateSubscription::new(factory, "rt/secondary_imu", hg::ImuState::default()).await?)
    } else {
        None
    };
    state.wait_for_connection().await?;

    let mut time = 0.0_f64;
    let mut ticks = 0_u32;
    println!("Press Ctrl-C to stop.");

    loop {
        state.update_joystick();
        let low_state = state.message();
        publisher.message.mode_machine = low_state.mode_machine;

        // 每帧先给出全关节的默认指令：零位 + 固定增益。
        for (offset, joint) in spec.hg_joints.iter().enumerate() {
            let command = &mut publisher.message.motor_cmd[*joint];
            command.mode = 1;
            command.tau = 0.0;
            command.q = 0.0;
            command.dq = 0.0;
            command.kp = spec.kp[offset];
            command.kd = spec.kd[offset];
        }

        time += CONTROL_DT;
        if time < DURATION {
            // 阶段一：从当前姿态线性收敛到零位。
            let ratio = (time / DURATION).clamp(0.0, 1.0) as f32;
            for joint in spec.hg_joints {
                publisher.message.motor_cmd[*joint].q =
                    (1.0 - ratio) * low_state.motor_state[*joint].q;
            }
            publisher.message.mode_pr = 0;
        } else if time < DURATION * 2.0 {
            // 阶段二：串联模式，脚踝 pitch/roll 正弦摆动。
            publisher.message.mode_pr = 0;
            let t = time - DURATION;
            let phase = (2.0 * std::f64::consts::PI * t).sin();
            let left_pitch = spec.pitch_amplitude * phase;
            let left_roll = spec.roll_amplitude * phase;
            let right_pitch = spec.pitch_amplitude * phase;
            let right_roll = -spec.roll_amplitude * phase;
            publisher.message.motor_cmd[spec.left_pitch].q = left_pitch as f32;
            publisher.message.motor_cmd[spec.left_roll].q = left_roll as f32;
            publisher.message.motor_cmd[spec.right_pitch].q = right_pitch as f32;
            publisher.message.motor_cmd[spec.right_roll].q = right_roll as f32;
        } else if let Some(ab) = &spec.ab {
            // 阶段三：并联模式，A/B 两个电机以 π 相位差摆动。
            publisher.message.mode_pr = 1;
            let t = time - DURATION * 2.0;
            let phase_a = (std::f64::consts::PI * t).sin();
            let phase_b = (std::f64::consts::PI * t + std::f64::consts::PI).sin();
            let left_a = ab.a_amplitude * phase_a;
            let left_b = ab.b_amplitude * phase_b;
            let right_a = -left_a;
            let right_b = -left_b;
            publisher.message.motor_cmd[ab.left_a].q = left_a as f32;
            publisher.message.motor_cmd[ab.left_b].q = left_b as f32;
            publisher.message.motor_cmd[ab.right_a].q = right_a as f32;
            publisher.message.motor_cmd[ab.right_b].q = right_b as f32;
        }

        publisher.publish().await?;

        ticks += 1;
        if ticks.is_multiple_of(500) {
            let rpy = low_state.imu_state.rpy;
            println!("IMU.pelvis.rpy: {:.2} {:.2} {:.2}", rpy[0], rpy[1], rpy[2]);
            if let Some(torso) = &torso {
                let rpy = torso.message().rpy;
                println!("IMU.torso.rpy: {:.2} {:.2} {:.2}", rpy[0], rpy[1], rpy[2]);
            }
            let joystick = &state.remote.joystick;
            println!(
                "gamepad: A={} B={} X={} Y={}",
                joystick.a.state.pressed,
                joystick.b.state.pressed,
                joystick.x.state.pressed,
                joystick.y.state.pressed
            );
        }

        tokio::time::sleep(Duration::from_millis(2)).await;
    }
}
