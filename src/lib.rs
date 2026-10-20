//! Unitree SDK2 clients and DDS messages, with asynchronous Tokio I/O.
//!
//! Enable the feature matching your robot. Common RPC and channel functionality
//! remains available without a device feature. SDK logic is implemented in
//! Rust; the `cyclonedds` transport uses native Eclipse CycloneDDS.

#![doc = include_str!("../README.md")]

pub mod channel;
pub mod crc;
pub mod error;
pub mod idl;
mod json;
pub mod low_level;
pub mod robots;
pub mod rpc;
pub mod utils;

pub use error::{Error, Result};
