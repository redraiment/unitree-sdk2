//! R1（A5，5 自由度手臂）腕关节摆动示例。
//!
//! 上游：`providers/unitree_sdk2/example/r1/low_level/r1_A5_wrist_swing_example.cpp`
//!
//! 先收敛到零位 2 秒，然后循环「腕 roll 摆动 2 秒 → 头 yaw 摆动 2 秒」。
//! 运行前需释放运动服务占用（脚本会自动尝试 Release Mode）：
//! `cargo run --features r1 --bin r1_a5_wrist_swing`

use unitree_sdk2::Result;
use unitree_sdk2::transport::ChannelFactory;

#[path = "shared/r1_wrist_swing.rs"]
mod r1_wrist_swing;

use r1_wrist_swing::Spec;
use r1_wrist_swing::Stage;

/// 12 个受控电机在 `LowState.motor_state` 中的下标（R1Z 需要重映射）。
const JOINTS: [usize; 12] = [15, 16, 17, 18, 19, 22, 23, 24, 25, 26, 29, 30];

const KP: [f32; 12] = [
    100.0, 100.0, 100.0, 100.0, 50.0, 100.0, 100.0, 100.0, 100.0, 50.0, 50.0, 10.0,
];

const KD: [f32; 12] = [2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 0.1];

const STAGES: [Stage; 2] = [
    // 左腕 roll 19 / 右腕 roll 26。
    (19, 26),
    // 只摆头 yaw 30。
    (30, 30),
];

#[tokio::main]
async fn main() -> Result<()> {
    println!(" --- Unitree Robotics --- ");
    println!("     R1 A5 Wrist Swing Example");

    let factory = ChannelFactory::new(0).await?;

    let spec = Spec {
        hg_joints: &JOINTS,
        kp: &KP,
        kd: &KD,
        stages: &STAGES,
    };

    r1_wrist_swing::run(&factory, &spec).await?;

    Ok(())
}
