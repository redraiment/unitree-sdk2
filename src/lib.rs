//! 使用 Tokio 异步 I/O 的宇树 SDK2 客户端和 DDS 消息。
//!
//! 启用与机器人匹配的功能特性。通用 RPC 和通道功能在未启用设备特性时仍可使用。
//! SDK 逻辑使用 Rust 实现；DDS 传输通过 FFI 绑定调用原生 Eclipse CycloneDDS。

#![doc = include_str!("../README.md")]

pub mod channel;
pub mod crc;
pub mod dds;
pub mod error;
pub mod idl;
mod json;
pub mod low_level;
pub mod robots;
pub mod rpc;
pub mod utils;

pub use error::{Error, Result};

#[cfg(test)]
mod interop_tests;
