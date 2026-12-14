//! R1Z 上肢摆动示例的共用实现，对应 `r1_A5_wrist_swing_example.cpp`（5 自由度手臂）
//! 与 `r1_A7_wrist_swing_example.cpp`（7 自由度手臂）。
//!
//! 两个示例只在关节表、增益表与摆动阶段数上不同：A5 是「腕 roll → 头 yaw」两段，
//! A7 是「腕 roll → 腕 pitch → 腕 yaw → 头 yaw」四段，每段 2 秒；时间轴用
//! `fmod` 无限循环，与上游一致。上游用两个自由运行线程（2 ms 写指令 + 2 ms 计算），
//! 这里合并成单异步循环。

#![allow(dead_code)]

#[path = "hg_low_level.rs"]
mod hg_low_level;

use hg_low_level::low_cmd_publisher;
use hg_low_level::low_state_subscription;

use std::time::Duration;
use unitree_sdk2::Result;
#[cfg(feature = "g1")]
use unitree_sdk2::robot::g1::motion_switcher::MotionSwitcherClient;
#[cfg(all(feature = "h1", not(feature = "g1"), not(feature = "h2")))]
use unitree_sdk2::robot::h1::motion_switcher::MotionSwitcherClient;
#[cfg(all(feature = "h2", not(feature = "g1")))]
use unitree_sdk2::robot::h2::motion_switcher::MotionSwitcherClient;
#[cfg(all(
    feature = "r1",
    not(feature = "g1"),
    not(feature = "h2"),
    not(feature = "h1")
))]
use unitree_sdk2::robot::r1::motion_switcher::MotionSwitcherClient;
use unitree_sdk2::transport::ChannelFactory;

const CONTROL_DT: f64 = 0.002;
const DURATION: f64 = 2.0;
/// 摆动幅度：30°。
const AMPLITUDE: f64 = 30.0;

/// 一段摆动：(左关节, 右关节) 在 `LowState.motor_state` 中的下标。
/// 左右下标相同时表示只有一个关节摆动（例如摆头）。
pub type Stage = (usize, usize);

pub struct Spec<'a> {
    pub hg_joints: &'a [usize],
    pub kp: &'a [f32],
    pub kd: &'a [f32],
    pub stages: &'a [Stage],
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
    state.wait_for_connection().await?;

    let mut time = 0.0_f64;
    println!("Press Ctrl-C to stop.");

    loop {
        state.update_joystick();
        let low_state = state.message();
        publisher.message.mode_machine = low_state.mode_machine;
        publisher.message.mode_pr = 0;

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
        } else {
            let cycle = spec.stages.len() as f64 * DURATION;
            let t = (time - DURATION) % cycle;
            let phase = t % DURATION;
            let angle = std::f64::consts::PI * AMPLITUDE / 180.0
                * (2.0 * std::f64::consts::PI * phase / DURATION).sin();
            let index = (t / DURATION) as usize;
            let (left, right) = spec.stages[index];

            publisher.message.motor_cmd[left].q = angle as f32;
            if right != left {
                publisher.message.motor_cmd[right].q = -angle as f32;
            }
        }

        publisher.publish().await?;
        tokio::time::sleep(Duration::from_millis(2)).await;
    }
}
