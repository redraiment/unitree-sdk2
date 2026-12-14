//! 低层双臂轨迹跟踪示例的共用实现，对应 `g1_dual_arm_example.cpp` 与
//! `h2_dual_arm_example.cpp`、`h2x_dual_arm_example.cpp`。
//!
//! 上游先用 3 秒把全身收敛到零位，再按 500 Hz 回放 `motion.seq` 里 14 个手臂关节
//! （15～28 号）的角度；H2/H2X 以 0.6 倍速回放，G1 原速。
//!
//! 与上游差异：上游把轨迹帧和指令放在两个线程里交换，这里按单异步循环 2 ms 一拍
//! 直接读最新 `LowState` 并发布，屏蔽了跨线程缓冲。

#![allow(dead_code)]

#[path = "hg_low_level.rs"]
mod hg_low_level;

use hg_low_level::low_cmd_publisher;
use hg_low_level::low_state_subscription;

use std::path::Path;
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

#[path = "motion_seq.rs"]
mod motion_seq;

const CONTROL_DT: f64 = 0.002;
const ZERO_DURATION: f64 = 3.0;

pub struct Spec<'a> {
    /// 每个电机在 `LowState.motor_state` 中的下标。
    pub hg_joints: &'a [usize],
    pub kp: &'a [f32],
    pub kd: &'a [f32],
    /// 轨迹第一列对应的关节下标（上游固定为 15）。
    pub first_arm_joint: usize,
    /// 轨迹最后一列对应的关节下标（上游固定为 28）。
    pub last_arm_joint: usize,
    /// 回放速度倍率：G1 为 1.0，H2/H2X 为 0.6。
    pub speed_scale: f64,
}

pub async fn run(factory: &ChannelFactory, spec: &Spec<'_>, seq_path: &str) -> Result<()> {
    let frames = motion_seq::load(Path::new(seq_path));
    if frames.is_empty() {
        println!("未在 {seq_path} 中找到轨迹帧，请检查 behavior_lib/motion.seq 是否存在");
        return Ok(());
    }
    if let Some(frame) = frames.first()
        && frame.len() != spec.last_arm_joint - spec.first_arm_joint + 1
    {
        println!(
            "轨迹列数 {} 与手臂关节数 {} 不符",
            frame.len(),
            spec.last_arm_joint - spec.first_arm_joint + 1
        );
        return Ok(());
    }
    println!("Loaded {} frames from {seq_path}", frames.len());

    // 低层示例要求运动服务已释放占用。
    let switcher = MotionSwitcherClient::connect(factory).await?;
    switcher.transport().set_timeout(Duration::from_secs(5));
    let mut mode = switcher.check_mode().await?;
    while !mode.name.is_empty() {
        println!("Try to deactivate the motion control-related service.");
        match switcher.release_mode().await {
            Ok(()) => println!("ReleaseMode succeeded."),
            Err(error) => println!("ReleaseMode failed. Error code: {}", error.code()),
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
        let low_state = state.message();
        publisher.message.mode_machine = low_state.mode_machine;
        // 全身低层示例里踝关节按串联（pitch/roll）语义解释。
        publisher.message.mode_pr = 0;

        if time < ZERO_DURATION {
            let ratio = (time / ZERO_DURATION).clamp(0.0, 1.0) as f32;
            for (offset, joint) in spec.hg_joints.iter().enumerate() {
                let command = &mut publisher.message.motor_cmd[*joint];
                command.mode = 1;
                command.tau = 0.0;
                command.q = (1.0 - ratio) * low_state.motor_state[*joint].q;
                command.dq = 0.0;
                command.kp = spec.kp[offset];
                command.kd = spec.kd[offset];
            }
        } else {
            let frame_index = (((time - ZERO_DURATION) * spec.speed_scale) / CONTROL_DT) as usize;
            let frame_index = frame_index.min(frames.len() - 1);
            if frame_index.is_multiple_of(100) {
                println!("Frame Index: {frame_index}");
            }

            let frame = &frames[frame_index];
            for (offset, joint) in spec.hg_joints.iter().enumerate() {
                let command = &mut publisher.message.motor_cmd[*joint];
                command.mode = 1;
                command.tau = 0.0;
                command.q = if (spec.first_arm_joint..=spec.last_arm_joint).contains(joint) {
                    frame[*joint - spec.first_arm_joint] as f32
                } else {
                    0.0
                };
                command.dq = 0.0;
                command.kp = spec.kp[offset];
                command.kd = spec.kd[offset];
            }
        }

        publisher.publish().await?;
        time += CONTROL_DT;
        if time >= ZERO_DURATION + frames.len() as f64 * CONTROL_DT / spec.speed_scale {
            time = 0.0;
        }
        tokio::time::sleep(Duration::from_millis(2)).await;
    }
}
