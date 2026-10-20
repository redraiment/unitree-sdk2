//! DDS message declarations matching the upstream C++ IDL.
//! Regenerate with `python3 scripts/generate_idl.py --cpp ../unitree_sdk2`.

const DOUBLE_IMU_STATE_INFO: &[u8] =
    include_bytes!("metadata/hg_doubleimu/DoubleImuState.info.bin");
const DOUBLE_IMU_STATE_MAP: &[u8] = include_bytes!("metadata/hg_doubleimu/DoubleImuState.map.bin");

/// `unitree_hg_doubleimu::msg::dds_::doubleIMUState_` from `include/unitree/idl/hg_doubleimu/doubleIMUState_.hpp`.
#[derive(Clone, Debug, PartialEq, Default, cyclonedds::DdsTypeDerive)]
#[dds_typename("unitree_hg_doubleimu::msg::dds_::doubleIMUState_")]
#[dds_type_metadata(info = "DOUBLE_IMU_STATE_INFO", map = "DOUBLE_IMU_STATE_MAP")]
pub struct DoubleImuState {
    pub quaternion: [f32; 4],
    pub gyroscope: [f32; 3],
    pub accelerometer: [f32; 3],
    pub rpy: [f32; 3],
    pub temperature: i16,
    pub tick: u32,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::idl::test_support::{Sample, check};

    impl Sample for DoubleImuState {
        fn sample(seed: &mut u64) -> Self {
            Self {
                quaternion: Sample::sample(seed),
                gyroscope: Sample::sample(seed),
                accelerometer: Sample::sample(seed),
                rpy: Sample::sample(seed),
                temperature: Sample::sample(seed),
                tick: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn double_imu_state_cpp_wire_contract() {
        check::<DoubleImuState>(
            "unitree_hg_doubleimu::msg::dds_::doubleIMUState_",
            include_bytes!("fixtures/hg_doubleimu/DoubleImuState.cdr"),
        );
    }

    #[tokio::test]
    async fn cpp_metadata_creates_native_topics() {
        let factory =
            crate::channel::test_support::factory(224, crate::channel::ChannelQos::default()).await;
        factory
            .publisher::<DoubleImuState>("sdk2_schema_hg_doubleimu_DoubleImuState")
            .await
            .unwrap()
            .close()
            .await
            .unwrap();
        factory.close().await.unwrap();
    }
}
