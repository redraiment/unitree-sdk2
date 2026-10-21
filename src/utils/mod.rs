//! SDK 和控制应用使用的运行时工具。
//!
//! Tokio 的 [`tokio::sync::oneshot`] 和 [`tokio::task::JoinHandle`]
//! 替代上游的 promise 和线程封装；它们已提供取消、结果传递及错误传播，
//! 且不会阻塞运行时工作线程。

pub mod frequency;
pub mod joystick;
pub mod queue;
pub mod task;
