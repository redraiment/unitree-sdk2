//! 对应 `unitree_sdk2py/example/b2/camera/capture_image.py`：同时抓取前后相机图像。
//!
//! Python 示例依次调用前视、后视客户端各取一帧，分别写成
//! `front_img.jpg` 与 `back_img.jpg`；Rust 侧行为一致。
//!
//! 用法：`cargo run --features b2 --bin b2_camera`

use std::fs;
use std::time::Duration;
use unitree_sdk2::robot::b2::back_video::BackVideoClient;
use unitree_sdk2::robot::b2::front_video::FrontVideoClient;
use unitree_sdk2::transport::ChannelFactory;

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let factory = ChannelFactory::new(0).await?;

    let front = FrontVideoClient::connect(&factory).await?;
    front.transport().set_timeout(Duration::from_secs(3));
    let back = BackVideoClient::connect(&factory).await?;
    back.transport().set_timeout(Duration::from_secs(3));

    let sample = front.get_image_sample().await?;
    fs::write("front_img.jpg", &sample)?;
    println!(
        "Front Image Saved as: front_img.jpg, bytes: {}",
        sample.len()
    );

    let sample = back.get_image_sample().await?;
    fs::write("back_img.jpg", &sample)?;
    println!("Back Image Saved as: back_img.jpg, bytes: {}", sample.len());

    factory.close().await?;
    Ok(())
}
