//! G1D 升降柱的 PD 高度控制
//!
//! 实现见 `shared/height_demo.rs`，对应 `example/providers/unitree_sdk2/example/g1/g1d/g1d_height_control.cpp`。
//!
//! 用法：`cargo run --features g1 --bin g1d_height_control -- <目标高度 m>`

use std::env;
use unitree_sdk2::Result;
use unitree_sdk2::transport::ChannelFactory;

#[path = "shared/height_demo.rs"]
mod demo;

#[tokio::main]
async fn main() -> Result<()> {
    let target = match env::args().nth(1) {
        Some(value) => match value.parse::<f32>() {
            Ok(target) => target,
            Err(_) => {
                println!("Invalid target_height_m: {value}");
                return Ok(());
            }
        },
        None => {
            println!("Usage: g1d_height_control <target_height_m>");
            return Ok(());
        }
    };

    let factory = ChannelFactory::new(0).await?;
    demo::run(&factory, target, "G1D").await?;
    factory.close().await
}
