//! 对应 `example/g1/high_level/g1_arm5_sdk_dds_example.cpp`：用 5 自由度手臂 SDK 演示抬臂/落臂。
//!
//! 5 自由度手臂没有腕部三关节，肘部是 pitch + roll 两关节
//! （在 `unitree_hg` 消息里仍位于 18/19 与 25/26 号位置）。
//! 运行前请把 G1 悬挂固定，并确保手臂活动范围内没有人与障碍物。
//!
//! 用法：`cargo run --features g1 --bin g1_arm5_sdk`

use std::f32::consts::FRAC_PI_2;
use unitree_sdk2::Result;
use unitree_sdk2::transport::ChannelFactory;

#[path = "shared/arm_sdk.rs"]
mod arm_sdk;

/// 7 自由度机型的权重关节；5 自由度机型沿用同一位置。
const WEIGHT_JOINT: usize = 29;
/// 左肩 3 + 左肘 2 + 右肩 3 + 右肘 2 + 腰 3，共 13 个受控关节。
const JOINTS: [usize; 13] = [15, 16, 17, 18, 19, 22, 23, 24, 25, 26, 12, 13, 14];

#[tokio::main]
async fn main() -> Result<()> {
    let factory = ChannelFactory::new(0).await?;

    let init_pos = [0.0_f32; 13];
    let target_pos: [f32; 13] = [
        0.0, FRAC_PI_2, 0.0, FRAC_PI_2, 0.0, 0.0, -FRAC_PI_2, 0.0, FRAC_PI_2, 0.0, 0.0, 0.0, 0.0,
    ];
    let kp = [60.0_f32; 13];
    let kd = [1.5_f32; 13];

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
