//! 对应 `unitree_sdk2py/example/g1/audio/g1_audio_client_play_wav.py`：只播放本地 WAV。
//!
//! 流程与 A2 版本一致，仅机型命名空间不同。
//!
//! 用法：`cargo run --features g1 --bin g1_audio_play_wav -- [wav 路径]`

#[path = "shared/audio_demo.rs"]
mod audio_demo;

use std::env;
use std::time::Duration;
use unitree_sdk2::robot::g1::audio::AudioClient;
use unitree_sdk2::transport::ChannelFactory;

const DEFAULT_WAV: &str = "providers/unitree_sdk2_python/example/g1/audio/test.wav";

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let wav_path = env::args().nth(1).unwrap_or_else(|| DEFAULT_WAV.to_owned());

    let factory = ChannelFactory::new(0).await?;
    let mut client = AudioClient::connect(&factory).await?;
    client.transport().set_timeout(Duration::from_secs(10));
    audio_demo::play_wav_only(&mut client, &wav_path).await
}
