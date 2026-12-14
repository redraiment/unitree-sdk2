//! 音频示例的共用实现，供 `a2_audio`、`as2_audio`、`g1_audio`、`r1_audio` 复用。
//!
//! 该模块被多个示例二进制共用，个别入口在某个二进制中未使用属正常情况。

#![allow(dead_code)]

//! 上游四个 `*_audio_client_example.cpp` 除命名空间外完全相同，且各机型导出的
//! `AudioClient` 是同一个跨机型实现，因此整段流程只写一份。
//! 由于 `service` 模块不对外公开，这里按已启用的机型特性挑一个公开路径引入该类型
//! （同时启用多个机型特性时取值等价，只是同一个类型的别名）。

#[cfg(feature = "a2")]
use unitree_sdk2::robot::a2::audio::AudioClient;
#[cfg(all(feature = "as2", not(feature = "a2"), not(feature = "g1")))]
use unitree_sdk2::robot::as2::audio::AudioClient;
#[cfg(all(feature = "g1", not(feature = "a2")))]
use unitree_sdk2::robot::g1::audio::AudioClient;
#[cfg(all(
    feature = "r1",
    not(feature = "a2"),
    not(feature = "g1"),
    not(feature = "as2")
))]
use unitree_sdk2::robot::r1::audio::AudioClient;

use std::fs;
use std::io;
use std::net::Ipv4Addr;
use std::net::UdpSocket;
use std::time::Duration;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;
use unitree_sdk2::Result;
use unitree_sdk2::protocol::idl::ros2::StringMsg;
use unitree_sdk2::transport::ChannelFactory;

pub const AUDIO_SUBSCRIBE_TOPIC: &str = "rt/audio_msg";
pub const SAMPLE_RATE: u32 = 16000;
/// 上游分片大小：96000 字节，约 3 秒音频。
pub const CHUNK_SIZE: usize = 96000;

const GROUP_IP: Ipv4Addr = Ipv4Addr::new(239, 168, 123, 161);
const PORT: u16 = 5555;
/// 录音时长：16 kHz、单声道、16 bit、5 秒。
const RECORD_SECONDS: u32 = 5;
const RECORD_LEN: usize = (SAMPLE_RATE as usize) * 2 * (RECORD_SECONDS as usize);

/// 依次执行音量、TTS、WAV 播放、灯效与录音，与上游示例顺序一致。
pub async fn run(
    factory: &ChannelFactory,
    client: &mut AudioClient,
    wav_path: &str,
) -> std::result::Result<(), Box<dyn std::error::Error>> {
    spawn_asr_listener(factory).await?;

    let volume = client.get_volume().await?;
    println!("GetVolume volume = {volume}");
    client.set_volume(100).await?;
    println!("SetVolume to 100% ok");

    client
        .tts_maker("你好。我是宇树科技的机器人。例程启动成功", 0)
        .await?;
    println!("TtsMaker (chinese) ok");
    tokio::time::sleep(Duration::from_secs(5)).await;

    client
        .tts_maker(
            "Hello. I'm a robot from Unitree Robotics. The example has started successfully. ",
            1,
        )
        .await?;
    println!("TtsMaker (english) ok");
    tokio::time::sleep(Duration::from_secs(8)).await;

    play_wave(client, wav_path).await?;

    client.led_control(0, 255, 0).await?;
    tokio::time::sleep(Duration::from_secs(1)).await;
    client.led_control(0, 0, 0).await?;
    tokio::time::sleep(Duration::from_secs(1)).await;
    client.led_control(0, 0, 255).await?;

    println!("AudioClient api test finish, asr start...");
    // 录音是阻塞式套接字读取，放到阻塞线程池，避免占用异步工作线程。
    tokio::task::spawn_blocking(record).await??;
    println!("record finish! save to record.wav");

    Ok(())
}

/// 对应 Python 的 `*_audio_client_play_wav.py`：只做本地 WAV 播放。
pub async fn play_wav_only(
    client: &mut AudioClient,
    path: &str,
) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let wave = read_wave(path)?;
    println!("Read success: true");
    println!("Sample rate: {} Hz", wave.sample_rate);
    println!("Channels: {}", wave.channels);
    println!("PCM byte length: {}", wave.data.len());
    if wave.sample_rate != SAMPLE_RATE || wave.channels != 1 {
        println!("Failed to play: unsupported format (must be 16kHz mono)");
        return Ok(());
    }
    play_wave(client, path).await
}

/// 订阅 ASR 结果并打印，与上游 `rt/audio_msg` 回调行为一致。
async fn spawn_asr_listener(factory: &ChannelFactory) -> Result<()> {
    let asr = factory
        .subscriber::<StringMsg>(AUDIO_SUBSCRIBE_TOPIC)
        .await?;
    tokio::spawn(async move {
        while let Ok(message) = asr.recv().await {
            println!("Topic:\"{AUDIO_SUBSCRIBE_TOPIC}\" recv: {}", message.data);
        }
    });
    Ok(())
}

/// 读取 16 kHz 单声道 PCM 并按上游节奏分片下发，最后停止播放。
async fn play_wave(
    client: &mut AudioClient,
    path: &str,
) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let wave = match read_wave(path) {
        Ok(wave) => wave,
        Err(error) => {
            println!("audio file read error: {error}, skip play");
            return Ok(());
        }
    };
    println!(
        "wav file sample_rate = {} num_channels = {} filesize = {}",
        wave.sample_rate,
        wave.channels,
        wave.data.len()
    );
    if wave.sample_rate != SAMPLE_RATE || wave.channels != 1 {
        println!("audio file format error, please check!");
        return Ok(());
    }

    let stream_id = millis().to_string();
    let mut offset = 0;
    while offset < wave.data.len() {
        let end = (offset + CHUNK_SIZE).min(wave.data.len());
        client
            .play_stream("example", &stream_id, wave.data[offset..end].to_vec())
            .await?;
        println!("Playing size: {offset}");
        offset = end;
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
    client.play_stop(&stream_id).await?;
    Ok(())
}

struct Wave {
    sample_rate: u32,
    channels: u16,
    data: Vec<u8>,
}

/// 只解析上游用到的 PCM WAV 头：`fmt ` 与 `data` 两个块。
fn read_wave(path: &str) -> io::Result<Wave> {
    let bytes = fs::read(path)?;
    if bytes.len() < 12 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "not a wav file"));
    }

    let mut sample_rate = 0;
    let mut channels = 0;
    let mut data = Vec::new();
    let mut cursor = 12;
    while cursor + 8 <= bytes.len() {
        let id = &bytes[cursor..cursor + 4];
        let size = le_u32(&bytes[cursor + 4..cursor + 8]) as usize;
        let body = cursor + 8;
        let end = (body + size).min(bytes.len());
        match id {
            b"fmt " => {
                if size >= 16 {
                    channels = le_u16(&bytes[body + 2..body + 4]);
                    sample_rate = le_u32(&bytes[body + 4..body + 8]);
                }
            }
            b"data" => data.extend_from_slice(&bytes[body..end]),
            _ => {}
        }
        // 块长度按偶数字节对齐，与 WAV 规范一致。
        cursor = body + size + (size % 2);
    }

    Ok(Wave {
        sample_rate,
        channels,
        data,
    })
}

/// 从组播地址录制固定时长音频并写成 `record.wav`。
fn record() -> io::Result<()> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, PORT))?;
    socket.join_multicast_v4(&GROUP_IP, &Ipv4Addr::UNSPECIFIED)?;
    socket.set_read_timeout(Some(Duration::from_secs(1)))?;
    println!("start record!");

    let mut pcm = Vec::with_capacity(RECORD_LEN);
    let mut buffer = [0_u8; 3200];
    while pcm.len() < RECORD_LEN {
        match socket.recv(&mut buffer) {
            Ok(read) => {
                let remaining = RECORD_LEN - pcm.len();
                pcm.extend_from_slice(&buffer[..read.min(remaining)]);
            }
            // 超时说明组播暂时没有数据，继续等待，与上游阻塞读取等价。
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => continue,
            Err(error) => return Err(error),
        }
    }
    write_wave("record.wav", &pcm)
}

fn write_wave(path: &str, pcm: &[u8]) -> io::Result<()> {
    let data_len = pcm.len() as u32;
    let mut bytes = Vec::with_capacity(44 + pcm.len());
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_len).to_le_bytes());
    bytes.extend_from_slice(b"WAVE");
    bytes.extend_from_slice(b"fmt ");
    bytes.extend_from_slice(&16_u32.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    bytes.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes());
    bytes.extend_from_slice(&2_u16.to_le_bytes());
    bytes.extend_from_slice(&16_u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_len.to_le_bytes());
    bytes.extend_from_slice(pcm);
    fs::write(path, bytes)
}

fn le_u16(bytes: &[u8]) -> u16 {
    u16::from_le_bytes([bytes[0], bytes[1]])
}

fn le_u32(bytes: &[u8]) -> u32 {
    u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
}

fn millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis())
}
