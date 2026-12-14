//! 对应 `example/h1/high_level/h1_arm_sdk_dds_example.cpp`：H1 一代用 `unitree_go` 的 `LowCmd` 驱动手臂。
//!
//! 9 个受控关节：双肩各 3 + 双肘各 1 + 腰 yaw；权重写在 `motor_cmd[9].q`。
//! 注意 H1 一代的关节编号与 hg 机型不同（右臂在 12～15，左臂在 16～19）。
//! 运行前请把 H1 悬挂固定，并确保手臂活动范围内没有人与障碍物。
//!
//! 用法：`cargo run --features h1 --bin h1_arm_sdk`

use std::f32::consts::FRAC_PI_2;
use unitree_sdk2::Result;
use unitree_sdk2::transport::ChannelFactory;

#[path = "shared/arm_sdk.rs"]
mod arm_sdk;

const WEIGHT_JOINT: usize = 9;
/// 左肩 pitch/roll/yaw、左肘、右肩 pitch/roll/yaw、右肘、腰 yaw。
const JOINTS: [usize; 9] = [16, 17, 18, 19, 12, 13, 14, 15, 6];

#[tokio::main]
async fn main() -> Result<()> {
    let factory = ChannelFactory::new(0).await?;

    let init_pos = [0.0_f32; 9];
    let target_pos: [f32; 9] = [
        0.0, FRAC_PI_2, 0.0, FRAC_PI_2, 0.0, -FRAC_PI_2, 0.0, FRAC_PI_2, 0.0,
    ];
    let kp = [60.0_f32; 9];
    let kd = [1.5_f32; 9];

    let plan = arm_sdk::Plan {
        joints: &JOINTS,
        init_pos: &init_pos,
        target_pos: &target_pos,
        kp: &kp,
        kd: &kd,
    };
    arm_sdk::run_go(&factory, &plan, WEIGHT_JOINT).await?;
    factory.close().await
}
