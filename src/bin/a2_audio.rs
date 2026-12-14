//! 对应 `example/a2/audio/a2_audio_client_example.cpp`：音量、TTS、WAV 播放、灯效与录音。
//!
//! 与上游一致：先读音量并设为 100%，再依次播放中英文 TTS，然后把本地 `test.wav`
//! 按 96 KB 分片下发，最后做灯效往返并从组播录制 5 秒麦克风音频。
//!
//! 用法：`cargo run --features a2 --bin a2_audio -- [wav 路径]`

#[path = "shared/audio_demo.rs"]
mod audio_demo;

use std::env;
use std::time::Duration;
use unitree_sdk2::robot::a2::audio::AudioClient;
use unitree_sdk2::transport::ChannelFactory;

const DEFAULT_WAV: &str = "providers/unitree_sdk2/example/a2/audio/test.wav";

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let wav_path = env::args().nth(1).unwrap_or_else(|| DEFAULT_WAV.to_owned());

    let factory = ChannelFactory::new(0).await?;
    let mut client = AudioClient::connect(&factory).await?;
    client.transport().set_timeout(Duration::from_secs(10));
    audio_demo::run(&factory, &mut client, &wav_path).await
}
