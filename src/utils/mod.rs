//! Runtime utilities used by the SDK and control applications.
//!
//! Tokio's [`tokio::sync::oneshot`] and [`tokio::task::JoinHandle`] replace the
//! upstream promise and thread wrappers; they already provide cancellation,
//! result delivery, and error propagation without blocking a runtime worker.

pub mod frequency;
pub mod joystick;
pub mod queue;
pub mod task;
