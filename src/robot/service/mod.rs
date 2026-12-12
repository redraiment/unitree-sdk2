//! 跨机型复用的标准机器人服务客户端。

#[cfg(any(feature = "g1", feature = "a2", feature = "as2", feature = "r1"))]
pub(crate) mod audio;
#[cfg(any(feature = "go2", feature = "b2"))]
pub(crate) mod config;
pub mod motion_switcher;
