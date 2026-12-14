//! 对应 `example/r1/low_level/r1_ankle_swing_example.cpp`：R1 的 PR/AB 踝关节摆动。
//!
//! R1 只有 26 个电机，需要经 `joint_idx_in_idl` 映射到 hg 的 35 个槽位；
//! PR 阶段的 roll 幅度是 30°（G1 为 10°）。
//!
//! 三段流程（归零 → PR 摆动 → AB 摆动）实现见 `shared/ankle_swing.rs`。
//! 运行前请把机器人悬挂固定，并确认运动服务已释放占用。
//!
//! 用法：`cargo run --features r1 --bin r1_ankle_swing`

use std::f32::consts::PI;
use unitree_sdk2::Result;
use unitree_sdk2::transport::ChannelFactory;

#[path = "shared/ankle_swing.rs"]
mod ankle_swing;

const KP: [f32; 26] = [
    200.0, 200.0, 200.0, 200.0, 200.0, 200.0, 200.0, 200.0, 200.0, 200.0, 200.0, 200.0, 300.0,
    300.0, 100.0, 100.0, 100.0, 100.0, 50.0, 100.0, 100.0, 100.0, 100.0, 50.0, 50.0, 10.0,
];

const KD: [f32; 26] = [
    3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 5.0, 5.0, 2.0, 2.0, 2.0, 2.0, 2.0,
    2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 0.1,
];

const HG_JOINTS: [usize; 26] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 15, 16, 17, 18, 19, 22, 23, 24, 25, 26, 29, 30,
];

#[tokio::main]
async fn main() -> Result<()> {
    let factory = ChannelFactory::new(0).await?;
    let spec = ankle_swing::Spec {
        hg_joints: &HG_JOINTS,
        kp: &KP,
        kd: &KD,
        left_pitch: 4,
        left_roll: 5,
        right_pitch: 10,
        right_roll: 11,
        pitch_amplitude: PI as f64 * 30.0 / 180.0,
        roll_amplitude: PI as f64 * 30.0 / 180.0,
        ab: Some(ankle_swing::Ab {
            left_a: 5,
            left_b: 4,
            right_a: 11,
            right_b: 10,
            a_amplitude: PI as f64 * 30.0 / 180.0,
            b_amplitude: PI as f64 * 10.0 / 180.0,
        }),
        torso_imu: true,
    };
    ankle_swing::run(&factory, &spec).await?;
    factory.close().await
}
