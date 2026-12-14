//! 终止条件检查示例的共用实现，对应各机型 `*/low_level/terminations.cpp`。
//!
//! 上游循环调用 `bad_orientation` 与 `lost_connection` 两个内联函数，
//! 这里额外把 `rt/lowstate` 能推出的其余条件也一并打印，方便真机逐项验证。
//! 电池条件需要 `rt/bmsstate` 的 `BmsState`，本示例不订阅，故不检查。

#![allow(dead_code)]

#[path = "hg_low_level.rs"]
mod hg_low_level;

use std::time::Duration;
use unitree_sdk2::Result;
use unitree_sdk2::robot::low_level::terminations;
use unitree_sdk2::transport::ChannelFactory;

pub async fn run(factory: &ChannelFactory) -> Result<()> {
    let mut state = hg_low_level::low_state_subscription(factory).await?;
    state.set_timeout(Duration::from_millis(1000));

    println!("Checking terminations...");
    loop {
        let low_state = state.message();
        if terminations::bad_orientation(&low_state, terminations::DEFAULT_ORIENTATION_LIMIT) {
            println!("Bad orientation detected!");
        }
        if terminations::joint_vel_out_of_limit(
            &low_state,
            terminations::DEFAULT_JOINT_VELOCITY_LIMIT,
        ) {
            println!("Joint velocity out of limit!");
        }
        if terminations::ang_vel_out_of_limit(
            &low_state,
            terminations::DEFAULT_ANGULAR_VELOCITY_LIMIT,
        ) {
            println!("Angular velocity out of limit!");
        }
        if terminations::motor_winding_overheat(
            &low_state,
            terminations::DEFAULT_WINDING_TEMPERATURE_LIMIT,
        ) {
            println!("Motor winding overheat!");
        }
        if terminations::motor_casing_overheat(
            &low_state,
            terminations::DEFAULT_CASING_TEMPERATURE_LIMIT,
        ) {
            println!("Motor casing overheat!");
        }
        // 订阅器在超时窗口内没有收到任何样本，等价于上游的 lost_connection。
        if state.is_timeout() {
            println!("Lost connection!");
        }

        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}
