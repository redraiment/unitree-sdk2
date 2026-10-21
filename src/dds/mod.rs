//! 直接基于 Eclipse CycloneDDS C API 的 DDS 类型与策略。
//!
//! 机器人客户端使用异步 [`crate::channel`] 接口。
//! 本模块独立于第三方 Rust 传输封装，公开消息契约与 QoS 配置。

mod error;
mod qos;
mod transport;
mod types;

pub use error::{DdsError, DdsResult};
pub use qos::{
    DataRepresentation, DestinationOrder, Durability, History, IgnoreLocalKind, Liveliness,
    Ownership, PresentationAccessScope, Qos, QosBuilder, Reliability, TypeConsistency,
    TypeConsistencyPolicy,
};
pub(crate) use transport::{
    DataReader, DataWriter, DomainParticipant, Listener, Publisher, Subscriber,
};
pub use types::*;

#[cfg(test)]
mod tests;
