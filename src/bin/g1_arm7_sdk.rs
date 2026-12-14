//! 对应 `example/g1/high_level/g1_arm7_sdk_dds_example.cpp`：用 7 自由度手臂 SDK 演示抬臂/落臂。
//!
//! 运行前请把 G1 悬挂固定，并确保手臂活动范围内没有人与障碍物。
//! 用法：`cargo run --features g1 --bin g1_arm7_sdk`

use std::f32::consts::FRAC_PI_2;
use unitree_sdk2::Result;
use unitree_sdk2::robot::g1::low_level::JointIndex;
use unitree_sdk2::transport::ChannelFactory;

#[path = "shared/arm_sdk.rs"]
mod arm_sdk;

/// 7 自由度机型的权重关节。
const WEIGHT_JOINT: usize = 29;

#[tokio::main]
async fn main() -> Result<()> {
    let factory = ChannelFactory::new(0).await?;

    // 17 个受控关节：双臂各 7 个（肩 3 + 肘 1 + 腕 3）+ 腰部 3 个。
    let joints: Vec<usize> = [
        JointIndex::LeftShoulderPitch,
        JointIndex::LeftShoulderRoll,
        JointIndex::LeftShoulderYaw,
        JointIndex::LeftElbow,
        JointIndex::LeftWristRoll,
        JointIndex::LeftWristPitch,
        JointIndex::LeftWristYaw,
        JointIndex::RightShoulderPitch,
        JointIndex::RightShoulderRoll,
        JointIndex::RightShoulderYaw,
        JointIndex::RightElbow,
        JointIndex::RightWristRoll,
        JointIndex::RightWristPitch,
        JointIndex::RightWristYaw,
        JointIndex::WaistYaw,
        JointIndex::WaistRoll,
        JointIndex::WaistPitch,
    ]
    .iter()
    .map(|joint| *joint as usize)
    .collect();

    let init_pos = [0.0_f32; 17];
    // 双臂向前平举：左肩俯仰 +90°，右肩俯仰 -90°，其余保持零位。
    let target_pos: [f32; 17] = [
        0.0, FRAC_PI_2, 0.0, FRAC_PI_2, 0.0, 0.0, 0.0, 0.0, -FRAC_PI_2, 0.0, FRAC_PI_2, 0.0, 0.0,
        0.0, 0.0, 0.0, 0.0,
    ];
    let kp = [60.0_f32; 17];
    let kd = [1.5_f32; 17];

    let plan = arm_sdk::Plan {
        joints: &joints,
        init_pos: &init_pos,
        target_pos: &target_pos,
        kp: &kp,
        kd: &kd,
    };
    arm_sdk::run_hg(&factory, &plan, WEIGHT_JOINT).await?;
    factory.close().await
}
