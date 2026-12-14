//! 对应 `example/h1/high_level/h1_2_arm_sdk_dds_example.cpp`：H1-2 用 `unitree_hg` 的 `LowCmd` 驱动手臂。
//!
//! 15 个受控关节：双臂各 7（肩 3 + 肘 1 + 腕 3）+ 腰 yaw；权重写在 `motor_cmd[27].q`。
//! 与 G1 不同，这里按「肩 120 / 肘与腕 50 / 腰 200」给出分段增益，
//! 并把初始位姿设为 ±0.3 的肩 roll，避免抬臂时双臂相互碰撞。
//!
//! 运行前请把 H1-2 悬挂固定，并确保手臂活动范围内没有人与障碍物。
//! 用法：`cargo run --features h1 --bin h1_2_arm_sdk`

use std::f32::consts::FRAC_PI_2;
use unitree_sdk2::Result;
use unitree_sdk2::transport::ChannelFactory;

#[path = "shared/arm_sdk.rs"]
mod arm_sdk;

const WEIGHT_JOINT: usize = 27;
/// 左肩 3、左肘 1、左腕 3；右肩 3、右肘 1、右腕 3；腰 yaw 1。
const JOINTS: [usize; 15] = [13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 12];

#[tokio::main]
async fn main() -> Result<()> {
    let factory = ChannelFactory::new(0).await?;

    // 初始位姿把肩 roll 分开到 ±0.3，避免双臂贴身。
    let init_pos: [f32; 15] = [
        0.0, 0.3, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -0.3, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    ];
    let target_pos: [f32; 15] = [
        0.0, FRAC_PI_2, 0.0, FRAC_PI_2, 0.0, 0.0, 0.0, 0.0, -FRAC_PI_2, 0.0, FRAC_PI_2, 0.0, 0.0,
        0.0, 0.0,
    ];
    let kp: [f32; 15] = [
        120.0, 120.0, 80.0, 50.0, 50.0, 50.0, 50.0, 120.0, 120.0, 80.0, 50.0, 50.0, 50.0, 50.0,
        200.0,
    ];
    let kd: [f32; 15] = [
        2.0, 2.0, 1.5, 1.0, 1.0, 1.0, 1.0, 2.0, 2.0, 1.5, 1.0, 1.0, 1.0, 1.0, 2.0,
    ];

    let plan = arm_sdk::Plan {
        joints: &JOINTS,
        init_pos: &init_pos,
        target_pos: &target_pos,
        kp: &kp,
        kd: &kd,
    };
    arm_sdk::run_hg(&factory, &plan, WEIGHT_JOINT).await?;
    factory.close().await
}
