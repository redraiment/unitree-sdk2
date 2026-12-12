//! 直接基于 Eclipse CycloneDDS C API 的传输驱动实现。
//!
//! 对外由 [`crate::transport`] 统一暴露抽象通道与 QoS 契约，
//! 本模块封装原生 FFI 实体、内存管理与 XTypes 线格式映射。

mod error;
mod qos;
mod transport;
mod types;

pub use error::TransportError;
pub use error::TransportResult;
pub use qos::DataRepresentation;
pub use qos::DestinationOrder;
pub use qos::Durability;
pub use qos::History;
pub use qos::IgnoreLocalKind;
pub use qos::Liveliness;
pub use qos::Ownership;
pub use qos::PresentationAccessScope;
pub use qos::Qos;
pub use qos::QosBuilder;
pub use qos::Reliability;
pub use qos::TypeConsistency;
pub use qos::TypeConsistencyPolicy;
pub(crate) use transport::DataReader;
pub(crate) use transport::DataWriter;
pub(crate) use transport::DomainParticipant;
pub(crate) use transport::Listener;
pub(crate) use transport::Publisher;
pub(crate) use transport::Subscriber;
#[cfg(test)]
pub(crate) use types::CdrDeserializer;
#[cfg(test)]
pub(crate) use types::CdrEncoding;
#[cfg(test)]
pub(crate) use types::CdrSerializer;
pub use types::DdsField;
pub use types::DdsType;
pub use types::FieldKind;
pub use types::NativeSequence;
pub use types::OpsBuilder;
pub use types::WriteArena;

#[cfg(test)]
mod tests;
