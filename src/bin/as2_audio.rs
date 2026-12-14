//! 对应 `example/as2/audio/as2_audio_client_example.cpp`：音量、TTS、WAV 播放、灯效与录音。
//!
//! 流程与 A2 示例完全相同，仅机型命名空间不同，实现复用 `shared/audio_demo.rs`。
//!
//! 用法：`cargo run --features as2 --bin as2_audio -- [wav 路径]`

#[path = "shared/audio_demo.rs"]
mod audio_demo;

use std::env;
use std::time::Duration;
use unitree_sdk2::robot::as2::audio::AudioClient;
use unitree_sdk2::transport::ChannelFactory;

const DEFAULT_WAV: &str = "providers/unitree_sdk2/example/as2/audio/test.wav";

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let wav_path = env::args().nth(1).unwrap_or_else(|| DEFAULT_WAV.to_owned());

    let factory = ChannelFactory::new(0).await?;
    let mut client = AudioClient::connect(&factory).await?;
    client.transport().set_timeout(Duration::from_secs(10));
    audio_demo::run(&factory, &mut client, &wav_path).await
}
