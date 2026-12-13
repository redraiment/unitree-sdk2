//! 解码宇树 40 字节无线遥控器帧。
//!
//! 用法：`cargo run --bin remote_decode -- 0000ff...`；不传参数时解码全零帧。
//! 该示例不访问 DDS，可在任意机器上直接运行。

use std::env;
use unitree_sdk2::protocol::remote::RemoteData;

fn parse_frame(input: &str) -> Result<[u8; 40], String> {
    let hex: String = input.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    if hex.len() != 80 {
        return Err(format!("需要 80 个十六进制字符，实际 {}", hex.len()));
    }
    let mut frame = [0u8; 40];
    for (index, byte) in frame.iter_mut().enumerate() {
        let offset = index * 2;
        *byte = u8::from_str_radix(&hex[offset..offset + 2], 16).map_err(|e| e.to_string())?;
    }
    Ok(frame)
}

fn main() -> Result<(), String> {
    let frame = match env::args().nth(1) {
        Some(input) => parse_frame(&input)?,
        None => [0u8; 40],
    };
    let data = RemoteData::from_bytes(&frame);
    println!("{data:?}");
    Ok(())
}
