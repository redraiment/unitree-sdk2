//! 对应 `example/go2/go2_video_client.cpp`：后台取流并逐帧保存为 jpg。
//!
//! 上游读取 `(builtin)front_video` 的 JPEG 样本后按时间戳命名落盘，间隔 3 秒。
//! 本示例不解析 JPEG（机器人直接下发压缩帧），文件名改为 `image_<秒级时间戳>.jpg`。
//!
//! 用法：`cargo run --features go2 --bin go2_video`

use std::fs;
use std::time::Duration;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;
use unitree_sdk2::robot::go2::video::VideoClient;
use unitree_sdk2::transport::ChannelFactory;

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let factory = ChannelFactory::new(0).await?;
    let client = VideoClient::connect(&factory).await?;
    client.transport().set_timeout(Duration::from_secs(1));
    fs::create_dir_all("image")?;

    loop {
        match client.get_image_sample().await {
            Ok(sample) => {
                let seconds = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_or(0, |elapsed| elapsed.as_secs());
                let name = format!("image/image_{seconds}.jpg");
                fs::write(&name, &sample)?;
                println!("Image saved successfully as {name}");
            }
            Err(error) => eprintln!("Error: get image sample failed: {error}"),
        }
        tokio::time::sleep(Duration::from_secs(3)).await;
    }
}
