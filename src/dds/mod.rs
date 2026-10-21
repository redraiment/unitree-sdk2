//! DDS types and policies backed directly by Eclipse CycloneDDS's C API.
//!
//! Robot clients use the asynchronous [`crate::channel`] interfaces. This
//! module exposes the message contract and QoS configuration independently of
//! a third-party Rust transport wrapper.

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
