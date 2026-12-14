//! G1D/H2D 手臂正弦摆动的共用实现，对应 `g1d_arm_example.cpp` 与 `h2d_arm_example.cpp`。
//!
//! 两台机器的流程完全一致，差异只在腰部与双腿的增益：G1D 保留腰 yaw/pitch 刚度，
//! H2D 把腰部也置零，只让手臂跟随；因此增益表由调用方传入。
//!
//! 流程：等待 `rt/secondary_imu` 的躯干 IMU 与 `rt/lowstate` → 打印一次躯干姿态 →
//! 按遥控器 A 开始双臂正弦摆动 → 再按 A 退出。

#![allow(dead_code)]

#[path = "hg_low_level.rs"]
mod hg_low_level;

use hg_low_level::low_cmd_publisher;
use hg_low_level::low_state_subscription;

use std::time::Duration;
use unitree_sdk2::Result;
use unitree_sdk2::protocol::idl::hg;
use unitree_sdk2::robot::low_level::StateSubscription;
use unitree_sdk2::transport::ChannelFactory;

const NUM_MOTOR: usize = 29;
const LEFT_SHOULDER_PITCH: usize = 15;
const RIGHT_SHOULDER_PITCH: usize = 22;
/// 上游虽然每 5 ms 休眠一次，但控制时间轴仍按 2 ms 步进。
const CONTROL_DT: f64 = 0.002;

pub async fn run(factory: &ChannelFactory, kp: &[f32], kd: &[f32]) -> Result<()> {
    let mut publisher = low_cmd_publisher(factory).await?;
    let mut state = low_state_subscription(factory).await?;
    let mut torso =
        StateSubscription::new(factory, "rt/secondary_imu", hg::ImuState::default()).await?;

    torso.wait_for_connection().await?;
    let torso_state = torso.message();
    println!("Torso IMU State: ");
    println!(
        "RPY = {}, {}, {}",
        torso_state.rpy[0], torso_state.rpy[1], torso_state.rpy[2]
    );
    println!(
        "Gyro = {}, {}, {}",
        torso_state.gyroscope[0], torso_state.gyroscope[1], torso_state.gyroscope[2]
    );

    state.wait_for_connection().await?;
    println!("Press button A on the remote control to continue!");
    wait_button_a(&mut state).await?;
    println!("A Pressed!");

    // 用当前关节角作为初始指令，避免起步时被拉回零位。
    let low_state = state.message();
    publisher.message.mode_pr = 0;
    publisher.message.mode_machine = low_state.mode_machine;
    for index in 0..NUM_MOTOR {
        let command = &mut publisher.message.motor_cmd[index];
        command.mode = 1;
        command.tau = 0.0;
        command.q = low_state.motor_state[index].q;
        command.dq = 0.0;
        command.kp = kp[index];
        command.kd = kd[index];
    }

    println!("Press button A on the remote control to exit the program!");
    let max_pitch = std::f64::consts::PI * 30.0 / 180.0;
    let mut time = 0.0_f64;
    loop {
        state.update_joystick();
        let left = max_pitch * (2.0 * std::f64::consts::PI * time).sin();
        let right = -left;
        publisher.message.motor_cmd[LEFT_SHOULDER_PITCH].q = left as f32;
        publisher.message.motor_cmd[RIGHT_SHOULDER_PITCH].q = right as f32;
        publisher.publish().await?;

        time += CONTROL_DT;

        if state.remote.joystick.a.state.pressed {
            println!("A Pressed, exiting.");
            break;
        }

        tokio::time::sleep(Duration::from_millis(5)).await;
    }

    publisher.close().await?;
    state.close().await?;
    torso.close().await
}

/// 等待 A 键按下，并等到松开后返回，避免“按一下触发两次”。
async fn wait_button_a(state: &mut StateSubscription<hg::LowState>) -> Result<()> {
    loop {
        tokio::time::sleep(Duration::from_millis(10)).await;
        state.update_joystick();
        if state.remote.joystick.a.state.pressed {
            while state.remote.joystick.a.state.pressed {
                state.update_joystick();
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
            return Ok(());
        }
    }
}
