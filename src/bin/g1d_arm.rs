//! G1D 手臂正弦摆动（腰 yaw/pitch 保持刚度）
//!
//! 实现见 `shared/arm_swing_demo.rs`，对应 `example/providers/unitree_sdk2/example/g1/g1d/g1d_arm_example.cpp`。
//! 运行前请把机器人悬挂固定，或用运动服务保持站立。
//!
//! 用法：`cargo run --features g1 --bin g1d_arm`

use unitree_sdk2::Result;
use unitree_sdk2::transport::ChannelFactory;

#[path = "shared/arm_swing_demo.rs"]
mod demo;

/// 双腿在 G1D 上不存在，刚度为 0。
const KP: [f32; 29] = [
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 60.0, 0.0, 40.0, 40.0, 40.0, 40.0,
    40.0, 40.0, 40.0, 40.0, 40.0, 40.0, 40.0, 40.0, 40.0, 40.0, 40.0,
];
const KD: [f32; 29] = [
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 1.0, 1.0, 1.0,
    1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0,
];

#[tokio::main]
async fn main() -> Result<()> {
    let factory = ChannelFactory::new(0).await?;
    demo::run(&factory, &KP, &KD).await?;
    factory.close().await
}
