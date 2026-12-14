//! 对应 `example/h1/low_level/h1_27dof_example.cpp`：H1 27 自由度机型的 PR/AB 踝关节摆动。
//!
//! 三段流程（归零 → PR 摆动 → AB 摆动）实现见 `shared/ankle_swing.rs`。
//! 运行前请把机器人悬挂固定，并确认运动服务已释放占用。
//!
//! 用法：`cargo run --features h1 --bin h1_low_level_27dof`

use std::f32::consts::PI;
use unitree_sdk2::Result;
use unitree_sdk2::transport::ChannelFactory;

#[path = "shared/ankle_swing.rs"]
mod ankle_swing;

const KP: [f32; 27] = [
    100.0, 100.0, 100.0, 200.0, 80.0, 80.0, 100.0, 100.0, 100.0, 200.0, 80.0, 80.0, 100.0, 80.0,
    80.0, 80.0, 80.0, 80.0, 80.0, 80.0, 80.0, 80.0, 80.0, 80.0, 80.0, 80.0, 80.0,
];

const KD: [f32; 27] = [
    3.0, 3.0, 3.0, 5.0, 2.0, 2.0, 3.0, 3.0, 3.0, 5.0, 2.0, 2.0, 3.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0,
    2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0,
];

#[tokio::main]
async fn main() -> Result<()> {
    let factory = ChannelFactory::new(0).await?;
    let spec = ankle_swing::Spec {
        hg_joints: &[
            0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23,
            24, 25, 26,
        ],
        kp: &KP,
        kd: &KD,
        left_pitch: 4,
        left_roll: 5,
        right_pitch: 10,
        right_roll: 11,
        pitch_amplitude: PI as f64 * 30.0 / 180.0,
        roll_amplitude: PI as f64 * 10.0 / 180.0,
        ab: Some(ankle_swing::Ab {
            left_a: 5,
            left_b: 4,
            right_a: 11,
            right_b: 10,
            a_amplitude: PI as f64 * 30.0 / 180.0,
            b_amplitude: PI as f64 * 10.0 / 180.0,
        }),
        torso_imu: false,
    };
    ankle_swing::run(&factory, &spec).await?;
    factory.close().await
}
