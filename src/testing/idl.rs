//! DDS 线格式测试支撑：样本生成、与 C++ 字节比对及原生往返。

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

pub(crate) fn check<T>(typename: &str, golden: &[u8])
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
pub(crate) async fn native_roundtrip<T>(factory: &crate::transport::ChannelFactory, topic: &str)
where
    T: DdsType + Sample + Default + Debug + PartialEq + Sync + Clone,
{
    // 按进程隔离主题名，避免并发执行测试时串读其他进程的默认样本。
    let topic = format!("{topic}_{}", std::process::id());
    let subscriber = factory.subscriber::<T>(&topic).await.unwrap();
    let publisher = factory.publisher::<T>(&topic).await.unwrap();
    for value in [T::sample(&mut 0), T::default()] {
        publisher
            .write_with_wait(value.clone(), std::time::Duration::from_secs(2))
            .await
            .unwrap();
        let received = tokio::time::timeout(std::time::Duration::from_secs(3), subscriber.recv())
            .await
            .expect("DDS native sample timeout")
            .unwrap();
        assert_eq!(received, value, "native round trip for {}", T::type_name());
    }
    publisher.close().await.unwrap();
    subscriber.close().await.unwrap();
}
