//! 使用 Tokio 异步 I/O 的宇树 SDK2 客户端与传输协议。
//!
//! 启用与机器人匹配的功能特性。通用传输、协议与运行时工具在未启用设备特性时仍可使用。
//! SDK 逻辑使用纯 Rust 实现；底层 DDS 传输封装在内部驱动模块中。

#![doc = include_str!("../README.md")]

pub mod error;
pub mod protocol;
pub mod robot;
pub mod runtime;
pub mod transport;

pub use error::Error;
pub use error::Result;
pub use protocol::rpc::LeaseClient;
pub use protocol::rpc::LeaseContext;
pub use protocol::rpc::RpcClient;
pub use transport::ChannelFactory;
pub use transport::ChannelPublisher;
pub use transport::ChannelQos;
pub use transport::ChannelSubscriber;
pub use transport::Qos;
pub use transport::QosBuilder;
pub use transport::Subscription;

#[cfg(test)]
mod interop_tests;
