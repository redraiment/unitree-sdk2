//! 与上游 C++ IDL 一致的 DDS 消息声明。
//! 使用 `python3 bin/generate_idl.py --cpp ../unitree_sdk2` 重新生成。

const DOUBLE_IMU_STATE_INFO: &[u8] =
    include_bytes!("metadata/hg_doubleimu/DoubleImuState.info.bin");
const DOUBLE_IMU_STATE_MAP: &[u8] = include_bytes!("metadata/hg_doubleimu/DoubleImuState.map.bin");

/// `unitree_hg_doubleimu::msg::dds_::doubleIMUState_`，来源：`include/unitree/idl/hg_doubleimu/doubleIMUState_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct DoubleImuState {
    pub quaternion: [f32; 4],
    pub gyroscope: [f32; 3],
    pub accelerometer: [f32; 3],
    pub rpy: [f32; 3],
    pub temperature: i16,
    pub tick: u32,
}

crate::impl_dds_type!(
    DoubleImuState, NativeDoubleImuState, "unitree_hg_doubleimu::msg::dds_::doubleIMUState_", DOUBLE_IMU_STATE_INFO, DOUBLE_IMU_STATE_MAP, {
        quaternion: [f32; 4],
        gyroscope: [f32; 3],
        accelerometer: [f32; 3],
        rpy: [f32; 3],
        temperature: i16,
        tick: u32,
    }
);

#[cfg(test)]
mod tests {
    use super::DoubleImuState;
    use crate::protocol::idl::test_support::Sample;
    use crate::protocol::idl::test_support::check;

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
            crate::transport::test_support::factory(224, crate::transport::ChannelQos::default())
                .await;
        crate::protocol::idl::test_support::native_roundtrip::<DoubleImuState>(
            &factory,
            "sdk2_schema_hg_doubleimu_DoubleImuState",
        )
        .await;
        factory.close().await.unwrap();
    }
}
