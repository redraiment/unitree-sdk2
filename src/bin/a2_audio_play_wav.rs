//! 对应 `unitree_sdk2py/example/a2/audio/a2_audio_client_play_wav.py`：只播放本地 WAV。
//!
//! Python 示例用 `wav.py` 的 `read_wav` / `play_pcm_stream` 直接下发 PCM；
//! Rust 侧复用 `shared/audio_demo.rs` 的解析与分片逻辑。
//!
//! 用法：`cargo run --features a2 --bin a2_audio_play_wav -- [wav 路径]`

#[path = "shared/audio_demo.rs"]
mod audio_demo;

use std::env;
use std::time::Duration;
use unitree_sdk2::robot::a2::audio::AudioClient;
use unitree_sdk2::transport::ChannelFactory;

const DEFAULT_WAV: &str = "providers/unitree_sdk2_python/example/a2/audio/test.wav";

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let wav_path = env::args().nth(1).unwrap_or_else(|| DEFAULT_WAV.to_owned());

    let factory = ChannelFactory::new(0).await?;
    let mut client = AudioClient::connect(&factory).await?;
    client.transport().set_timeout(Duration::from_secs(10));
    audio_demo::play_wav_only(&mut client, &wav_path).await
}
