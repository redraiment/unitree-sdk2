//! 与宇树 SDK2 协议线格式兼容的 DDS 消息。
//!
//! Rust 名称遵循常规命名规范，`DdsType` 保留原始 DDS 完全限定名
//! 及 C++ SDK 的 XTypes 元数据。数值宽度、数组长度、声明顺序和全零默认值均遵循 C++。
//!
//! `Default` 替代 Python `idl/default.py` 中的工厂函数。
//! 手部消息序列默认与 C++ 一样为空；使用 `HandCmd::with_motor_count(7)`
//! 及 `HandState::with_counts(7, 7)` 可得到 Python 预分配的手部结构。
//! [`ros2::StringMsg`] 等 Rust 名称保留原始 DDS 名称；
//! 上游 Python 导入模块中的别名不会定义额外的线格式类型。
//! Go 系列的 `LidarState` 包含 C++ 的 `dirty_percentage` 字段，
//! 较旧的 Python 声明中没有该字段。
//!
//! 文本字段使用 Rust `String` 及 SDK 的原生 DDS 字符串转换：
//! 写入时拒绝内嵌 NUL 字节，读取时对非 UTF-8 输入采用有损解码。
//! 任意二进制数据应放入 `Vec<u8>` 字段。与 C++ `std::string` 相比，这是传输层的限制。

mod generated;
pub use generated::api;
#[cfg(any(
    feature = "go2",
    feature = "b2",
    feature = "h1",
    feature = "a2",
    feature = "as2",
    feature = "g1"
))]
pub use generated::go2;
#[cfg(any(feature = "g1", feature = "h1", feature = "h2", feature = "r1"))]
pub use generated::hg;
#[cfg(any(feature = "g1", feature = "h1", feature = "h2", feature = "r1"))]
pub use generated::hg_doubleimu;
pub use generated::ros2;

#[cfg(any(feature = "g1", feature = "h1", feature = "h2", feature = "r1"))]
mod constructors;
mod crc;

/// ROS 2 点云元素的数据类型标识符。
pub mod point_field {
    pub const INT8: u8 = 1;
    pub const UINT8: u8 = 2;
    pub const INT16: u8 = 3;
    pub const UINT16: u8 = 4;
    pub const INT32: u8 = 5;
    pub const UINT32: u8 = 6;
    pub const FLOAT32: u8 = 7;
    pub const FLOAT64: u8 = 8;
}
