//! Wire-compatible DDS messages for the Unitree SDK2 protocols.
//!
//! Rust names follow normal naming conventions while `DdsType` preserves the
//! original fully qualified DDS name and the C++ SDK's XTypes metadata. Numeric
//! widths, array lengths, declaration order, and zero defaults follow C++.
//!
//! `Default` replaces the Python `idl/default.py` factories. Hand message
//! sequences are empty by default as in C++; use `HandCmd::with_motor_count(7)`
//! and `HandState::with_counts(7, 7)` for Python's preallocated hand shapes.
//! Rust names such as [`ros2::StringMsg`] keep their original DDS names; aliases
//! in upstream Python import modules do not define additional wire types.
//! The Go-family `LidarState` includes C++'s `dirty_percentage` field, which is
//! absent from the older Python declaration.
//!
//! Text fields use Rust `String` and the SDK's native DDS
//! string conversion: embedded NUL bytes are rejected on write and non-UTF-8
//! input is decoded lossily on read. Arbitrary binary data belongs in `Vec<u8>`
//! fields. This is a transport limitation compared with C++ `std::string`.

pub mod api;
#[cfg(any(feature = "g1", feature = "h1", feature = "h2", feature = "r1"))]
mod constructors;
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

/// ROS 2 point-cloud element datatype identifiers.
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
    use crate::dds::{CdrDeserializer, CdrEncoding, CdrSerializer, DdsType};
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
        // Empty sequences/strings and the zero constructors are separate paths
        // in the DDS native conversion, so exercise them for every message.
        let zero = T::default();
        let zero_bytes = CdrSerializer::serialize(&zero, CdrEncoding::Xcdr1).unwrap();
        assert_eq!(
            CdrDeserializer::<T>::deserialize(&zero_bytes, CdrEncoding::Xcdr1).unwrap(),
            zero
        );
    }

    /// Exercise discovery, native write conversion, reader loans, and owned
    /// receive conversion for every generated type, including its empty case.
    pub(super) async fn native_roundtrip<T>(factory: &crate::channel::ChannelFactory, topic: &str)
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
