//! 对应 `example/go2/front_camera/capture_image.py`：抓取一帧前视相机图像。
//!
//! Python 示例调用一次 `GetImageSample` 并写入 `./img.jpg`，随后退出；
//! Rust 侧行为一致，方便在真机上快速验证相机链路。
//!
//! 用法：`cargo run --features go2 --bin go2_camera -- [输出路径，默认 img.jpg]`

use std::env;
use std::fs;
use std::time::Duration;
use unitree_sdk2::robot::go2::video::VideoClient;
use unitree_sdk2::transport::ChannelFactory;

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let path = env::args().nth(1).unwrap_or_else(|| "./img.jpg".to_owned());

    let factory = ChannelFactory::new(0).await?;
    let client = VideoClient::connect(&factory).await?;
    client.transport().set_timeout(Duration::from_secs(3));

    let sample = client.get_image_sample().await?;
    fs::write(&path, &sample)?;
    println!("ImageName: {path}, bytes: {}", sample.len());

    factory.close().await?;
    Ok(())
}
