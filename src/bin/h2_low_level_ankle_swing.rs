//! 对应 `example/h2/low_level/h2_ankle_swing_example.cpp`：H2 只有 PR 阶段的踝关节摆动。
//!
//! H2 的踝 roll 在 4 号位、pitch 在 5 号位（与 G1 相反），PR 阶段结束后回到零位。
//!
//! 三段流程（归零 → PR 摆动 → 回到零位）实现见 `shared/ankle_swing.rs`。
//! 运行前请把机器人悬挂固定，并确认运动服务已释放占用。
//!
//! 用法：`cargo run --features h2 --bin h2_low_level_ankle_swing`

use std::f32::consts::PI;
use unitree_sdk2::Result;
use unitree_sdk2::transport::ChannelFactory;

#[path = "shared/ankle_swing.rs"]
mod ankle_swing;

const KP: [f32; 31] = [
    150.0, 150.0, 150.0, 250.0, 60.0, 90.0, 150.0, 150.0, 150.0, 250.0, 60.0, 90.0, 200.0, 200.0,
    200.0, 90.0, 60.0, 20.0, 60.0, 4.0, 4.0, 4.0, 90.0, 60.0, 20.0, 60.0, 4.0, 4.0, 4.0, 30.0,
    30.0,
];

const KD: [f32; 31] = [
    2.0, 2.0, 2.0, 2.0, 0.3, 0.1, 2.0, 2.0, 2.0, 2.0, 0.3, 0.1, 2.5, 5.0, 5.0, 2.0, 1.0, 0.4, 1.0,
    0.2, 0.2, 0.2, 2.0, 1.0, 0.4, 1.0, 0.2, 0.2, 0.2, 1.0, 1.0,
];

#[tokio::main]
async fn main() -> Result<()> {
    let factory = ChannelFactory::new(0).await?;
    let spec = ankle_swing::Spec {
        hg_joints: &[
            0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23,
            24, 25, 26, 27, 28, 29, 30,
        ],
        kp: &KP,
        kd: &KD,
        left_pitch: 5,
        left_roll: 4,
        right_pitch: 11,
        right_roll: 10,
        pitch_amplitude: PI as f64 * 30.0 / 180.0,
        roll_amplitude: PI as f64 * 10.0 / 180.0,
        ab: None,
        torso_imu: true,
    };
    ankle_swing::run(&factory, &spec).await?;
    factory.close().await
}
