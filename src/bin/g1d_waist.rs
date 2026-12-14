//! G1D 腰部 pitch 单关节往复
//!
//! 实现见 `shared/waist_demo.rs`，对应 `example/providers/unitree_sdk2/example/g1/g1d/g1d_waist_example.cpp`。
//!
//! 用法：`cargo run --features g1 --bin g1d_waist`

use unitree_sdk2::Result;
use unitree_sdk2::transport::ChannelFactory;

#[path = "shared/waist_demo.rs"]
mod demo;

#[tokio::main]
async fn main() -> Result<()> {
    let factory = ChannelFactory::new(0).await?;
    demo::run(&factory).await?;
    factory.close().await
}
