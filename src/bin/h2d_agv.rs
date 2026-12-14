//! H2D 底盘的速度与高度正弦联动
//!
//! 实现见 `shared/agv_demo.rs`，对应 `example/providers/unitree_sdk2/example/h2/h2d/h2d_agv_client_example.cpp`。
//!
//! 用法：`cargo run --features h2 --bin h2d_agv`

use unitree_sdk2::Result;
use unitree_sdk2::transport::ChannelFactory;

#[path = "shared/agv_demo.rs"]
mod demo;

#[tokio::main]
async fn main() -> Result<()> {
    let factory = ChannelFactory::new(0).await?;
    demo::run(&factory).await?;
    factory.close().await
}
