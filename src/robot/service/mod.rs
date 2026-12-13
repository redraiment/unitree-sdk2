//! 跨机型复用的标准机器人服务客户端。
//!
//! 本模块仅在本 crate 内可见。对外统一从 `robot::<型号>` 的薄壳重导出，
//! 保证同一客户端只有型号路径一个入口，避免 `robot::service::<X>` 与
//! `robot::g1::<X>` 并存造成选择困惑。

#[cfg(any(feature = "g1", feature = "a2", feature = "as2", feature = "r1"))]
pub(crate) mod audio;
#[cfg(any(feature = "go2", feature = "b2"))]
pub(crate) mod config;
#[cfg(any(
    feature = "go2",
    feature = "b2",
    feature = "g1",
    feature = "h1",
    feature = "h2",
    feature = "r1"
))]
pub mod motion_switcher;
