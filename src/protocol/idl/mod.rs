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

pub mod api;
#[cfg(any(feature = "g1", feature = "h1", feature = "h2", feature = "r1"))]
mod constructors;
mod crc;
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

#[cfg(test)]
pub(crate) mod test_support {
    use crate::transport::CdrDeserializer;
    use crate::transport::CdrEncoding;
    use crate::transport::CdrSerializer;
    use crate::transport::DdsType;
    use std::fmt::Debug;

    pub(crate) trait Sample {
        fn sample(seed: &mut u64) -> Self;
    }

    macro_rules! unsigned_sample {
        ($($t:ty),*) => {$(
            impl Sample for $t {
                fn sample(seed: &mut u64) -> Self {
                    *seed += 1;
                    (*seed * 131 + 17) as Self
                }
            }
        )*};
    }
    unsigned_sample!(u8, u16, u32, u64);

    macro_rules! signed_sample {
        ($($t:ty),*) => {$(
            impl Sample for $t {
                fn sample(seed: &mut u64) -> Self {
                    *seed += 1;
                    ((*seed * 113 + 29) as Self).wrapping_add(Self::MIN)
                }
            }
        )*};
    }
    signed_sample!(i8, i16, i32, i64);

    impl Sample for bool {
        fn sample(seed: &mut u64) -> Self {
            *seed += 1;
            *seed % 2 == 1
        }
    }
    impl Sample for f32 {
        fn sample(seed: &mut u64) -> Self {
            *seed += 1;
            *seed as f32 * 0.25 - 17.5
        }
    }
    impl Sample for f64 {
        fn sample(seed: &mut u64) -> Self {
            *seed += 1;
            *seed as f64 * 0.125 - 71.25
        }
    }
    impl Sample for String {
        fn sample(seed: &mut u64) -> Self {
            *seed += 1;
            format!("Unitree-{seed}-机器人")
        }
    }
    impl<T: Sample, const N: usize> Sample for [T; N] {
        fn sample(seed: &mut u64) -> Self {
            std::array::from_fn(|_| T::sample(seed))
        }
    }
    impl<T: Sample> Sample for Vec<T> {
        fn sample(seed: &mut u64) -> Self {
            (0..3).map(|_| T::sample(seed)).collect()
        }
    }

    pub(super) fn check<T>(typename: &str, golden: &[u8])
    where
        T: DdsType + Sample + Default + Debug + PartialEq,
    {
        assert_eq!(T::type_name(), typename);
        assert!(T::type_metadata_blobs().is_some());
        let populated = T::sample(&mut 0);
        let bytes = CdrSerializer::serialize(&populated, CdrEncoding::Xcdr1).unwrap();
        assert_eq!(
            bytes, golden,
            "XCDR1 layout differs from C++ fields for {typename}"
        );
        let decoded = CdrDeserializer::<T>::deserialize(golden, CdrEncoding::Xcdr1).unwrap();
        assert_eq!(decoded, populated);
        // 空序列、空字符串和全零构造函数在 DDS 原生转换中走不同路径，
        // 因此对每种消息都进行测试。
        let zero = T::default();
        let zero_bytes = CdrSerializer::serialize(&zero, CdrEncoding::Xcdr1).unwrap();
        assert_eq!(
            CdrDeserializer::<T>::deserialize(&zero_bytes, CdrEncoding::Xcdr1).unwrap(),
            zero
        );
    }

    /// 对每个生成类型及其空值情形，测试发现、原生写入转换、
    /// 读取器借用及取得所有权的接收转换。
    pub(super) async fn native_roundtrip<T>(factory: &crate::transport::ChannelFactory, topic: &str)
    where
        T: DdsType + Sample + Default + Debug + PartialEq + Sync + Clone,
    {
        let subscriber = factory.subscriber::<T>(topic).await.unwrap();
        let publisher = factory.publisher::<T>(topic).await.unwrap();
        for value in [T::sample(&mut 0), T::default()] {
            publisher
                .write_with_wait(value.clone(), std::time::Duration::from_secs(2))
                .await
                .unwrap();
            let received =
                tokio::time::timeout(std::time::Duration::from_secs(3), subscriber.recv())
                    .await
                    .expect("DDS native sample timeout")
                    .unwrap();
            assert_eq!(received, value, "native round trip for {}", T::type_name());
        }
        publisher.close().await.unwrap();
        subscriber.close().await.unwrap();
    }
}
