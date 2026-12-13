//! 由 `cargo xtask generate-idl` 生成的消息模块，勿手工修改。

pub mod api;
#[cfg(any(
    feature = "go2",
    feature = "b2",
    feature = "h1",
    feature = "a2",
    feature = "as2",
    feature = "g1"
))]
pub mod go2;
#[cfg(any(feature = "g1", feature = "h1", feature = "h2", feature = "r1"))]
pub mod hg;
#[cfg(any(feature = "g1", feature = "h1", feature = "h2", feature = "r1"))]
pub mod hg_doubleimu;
pub mod ros2;
