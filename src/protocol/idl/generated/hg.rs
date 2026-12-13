//! 与上游 C++ IDL 一致的 DDS 消息声明。
//! 使用 `python3 bin/generate_idl.py --cpp ../unitree_sdk2` 重新生成。

const AGV_BMS_STATE_INFO: &[u8] = include_bytes!("metadata/hg/AgvBmsState.info.bin");
const AGV_BMS_STATE_MAP: &[u8] = include_bytes!("metadata/hg/AgvBmsState.map.bin");

/// `unitree_hg::msg::dds_::AgvBmsState_`，来源：`include/unitree/idl/hg/AgvBmsState_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct AgvBmsState {
    pub software_version: String,
    pub battery_percentage: u8,
    pub current: i32,
    pub temperature: [i16; 3],
    pub docking_status: String,
    pub is_charging: bool,
    pub is_dc_connected: bool,
}

crate::impl_dds_type!(
    AgvBmsState, NativeAgvBmsState, "unitree_hg::msg::dds_::AgvBmsState_", AGV_BMS_STATE_INFO, AGV_BMS_STATE_MAP, {
        software_version: String,
        battery_percentage: u8,
        current: i32,
        temperature: [i16; 3],
        docking_status: String,
        is_charging: bool,
        is_dc_connected: bool,
    }
);

const BMS_CMD_INFO: &[u8] = include_bytes!("metadata/hg/BmsCmd.info.bin");
const BMS_CMD_MAP: &[u8] = include_bytes!("metadata/hg/BmsCmd.map.bin");

/// `unitree_hg::msg::dds_::BmsCmd_`，来源：`include/unitree/idl/hg/BmsCmd_.hpp`。
#[derive(Clone, Debug, PartialEq)]
pub struct BmsCmd {
    pub cmd: u8,
    pub reserve: [u8; 40],
}

impl Default for BmsCmd {
    fn default() -> Self {
        Self {
            cmd: Default::default(),
            reserve: std::array::from_fn(|_| Default::default()),
        }
    }
}

crate::impl_dds_type!(
    BmsCmd, NativeBmsCmd, "unitree_hg::msg::dds_::BmsCmd_", BMS_CMD_INFO, BMS_CMD_MAP, {
        cmd: u8,
        reserve: [u8; 40],
    }
);

const BMS_STATE_INFO: &[u8] = include_bytes!("metadata/hg/BmsState.info.bin");
const BMS_STATE_MAP: &[u8] = include_bytes!("metadata/hg/BmsState.map.bin");

/// `unitree_hg::msg::dds_::BmsState_`，来源：`include/unitree/idl/hg/BmsState_.hpp`。
#[derive(Clone, Debug, PartialEq)]
pub struct BmsState {
    pub version_high: u8,
    pub version_low: u8,
    pub r#fn: u8,
    pub cell_vol: [u16; 40],
    pub bmsvoltage: [u32; 3],
    pub current: i32,
    pub soc: u8,
    pub soh: u8,
    pub temperature: [i16; 12],
    pub cycle: u16,
    pub manufacturer_date: u16,
    pub bmsstate: [u32; 5],
    pub reserve: [u32; 3],
}

impl Default for BmsState {
    fn default() -> Self {
        Self {
            version_high: Default::default(),
            version_low: Default::default(),
            r#fn: Default::default(),
            cell_vol: std::array::from_fn(|_| Default::default()),
            bmsvoltage: std::array::from_fn(|_| Default::default()),
            current: Default::default(),
            soc: Default::default(),
            soh: Default::default(),
            temperature: std::array::from_fn(|_| Default::default()),
            cycle: Default::default(),
            manufacturer_date: Default::default(),
            bmsstate: std::array::from_fn(|_| Default::default()),
            reserve: std::array::from_fn(|_| Default::default()),
        }
    }
}

crate::impl_dds_type!(
    BmsState, NativeBmsState, "unitree_hg::msg::dds_::BmsState_", BMS_STATE_INFO, BMS_STATE_MAP, {
        version_high: u8,
        version_low: u8,
        r#fn: u8,
        cell_vol: [u16; 40],
        bmsvoltage: [u32; 3],
        current: i32,
        soc: u8,
        soh: u8,
        temperature: [i16; 12],
        cycle: u16,
        manufacturer_date: u16,
        bmsstate: [u32; 5],
        reserve: [u32; 3],
    }
);

const HAND_CMD_INFO: &[u8] = include_bytes!("metadata/hg/HandCmd.info.bin");
const HAND_CMD_MAP: &[u8] = include_bytes!("metadata/hg/HandCmd.map.bin");

/// `unitree_hg::msg::dds_::HandCmd_`，来源：`include/unitree/idl/hg/HandCmd_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct HandCmd {
    pub motor_cmd: Vec<crate::protocol::idl::hg::MotorCmd>,
    pub reserve: [u32; 4],
}

crate::impl_dds_type!(
    HandCmd, NativeHandCmd, "unitree_hg::msg::dds_::HandCmd_", HAND_CMD_INFO, HAND_CMD_MAP, {
        motor_cmd: Vec<crate::protocol::idl::hg::MotorCmd>,
        reserve: [u32; 4],
    }
);

const HAND_STATE_INFO: &[u8] = include_bytes!("metadata/hg/HandState.info.bin");
const HAND_STATE_MAP: &[u8] = include_bytes!("metadata/hg/HandState.map.bin");

/// `unitree_hg::msg::dds_::HandState_`，来源：`include/unitree/idl/hg/HandState_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct HandState {
    pub motor_state: Vec<crate::protocol::idl::hg::MotorState>,
    pub press_sensor_state: Vec<crate::protocol::idl::hg::PressSensorState>,
    pub imu_state: crate::protocol::idl::hg::ImuState,
    pub power_v: f32,
    pub power_a: f32,
    pub system_v: f32,
    pub device_v: f32,
    pub error: [u32; 2],
    pub reserve: [u32; 2],
}

crate::impl_dds_type!(
    HandState, NativeHandState, "unitree_hg::msg::dds_::HandState_", HAND_STATE_INFO, HAND_STATE_MAP, {
        motor_state: Vec<crate::protocol::idl::hg::MotorState>,
        press_sensor_state: Vec<crate::protocol::idl::hg::PressSensorState>,
        imu_state: crate::protocol::idl::hg::ImuState,
        power_v: f32,
        power_a: f32,
        system_v: f32,
        device_v: f32,
        error: [u32; 2],
        reserve: [u32; 2],
    }
);

const IMU_STATE_INFO: &[u8] = include_bytes!("metadata/hg/ImuState.info.bin");
const IMU_STATE_MAP: &[u8] = include_bytes!("metadata/hg/ImuState.map.bin");

/// `unitree_hg::msg::dds_::IMUState_`，来源：`include/unitree/idl/hg/IMUState_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ImuState {
    pub quaternion: [f32; 4],
    pub gyroscope: [f32; 3],
    pub accelerometer: [f32; 3],
    pub rpy: [f32; 3],
    pub temperature: i16,
}

crate::impl_dds_type!(
    ImuState, NativeImuState, "unitree_hg::msg::dds_::IMUState_", IMU_STATE_INFO, IMU_STATE_MAP, {
        quaternion: [f32; 4],
        gyroscope: [f32; 3],
        accelerometer: [f32; 3],
        rpy: [f32; 3],
        temperature: i16,
    }
);

const LOW_CMD_INFO: &[u8] = include_bytes!("metadata/hg/LowCmd.info.bin");
const LOW_CMD_MAP: &[u8] = include_bytes!("metadata/hg/LowCmd.map.bin");

/// `unitree_hg::msg::dds_::LowCmd_`，来源：`include/unitree/idl/hg/LowCmd_.hpp`。
#[derive(Clone, Debug, PartialEq)]
pub struct LowCmd {
    pub mode_pr: u8,
    pub mode_machine: u8,
    pub motor_cmd: [crate::protocol::idl::hg::MotorCmd; 35],
    pub reserve: [u32; 4],
    pub crc: u32,
}

impl Default for LowCmd {
    fn default() -> Self {
        Self {
            mode_pr: Default::default(),
            mode_machine: Default::default(),
            motor_cmd: std::array::from_fn(|_| Default::default()),
            reserve: std::array::from_fn(|_| Default::default()),
            crc: Default::default(),
        }
    }
}

crate::impl_dds_type!(
    LowCmd, NativeLowCmd, "unitree_hg::msg::dds_::LowCmd_", LOW_CMD_INFO, LOW_CMD_MAP, {
        mode_pr: u8,
        mode_machine: u8,
        motor_cmd: [crate::protocol::idl::hg::MotorCmd; 35],
        reserve: [u32; 4],
        crc: u32,
    }
);

const LOW_STATE_INFO: &[u8] = include_bytes!("metadata/hg/LowState.info.bin");
const LOW_STATE_MAP: &[u8] = include_bytes!("metadata/hg/LowState.map.bin");

/// `unitree_hg::msg::dds_::LowState_`，来源：`include/unitree/idl/hg/LowState_.hpp`。
#[derive(Clone, Debug, PartialEq)]
pub struct LowState {
    pub version: [u32; 2],
    pub mode_pr: u8,
    pub mode_machine: u8,
    pub tick: u32,
    pub imu_state: crate::protocol::idl::hg::ImuState,
    pub motor_state: [crate::protocol::idl::hg::MotorState; 35],
    pub wireless_remote: [u8; 40],
    pub reserve: [u32; 4],
    pub crc: u32,
}

impl Default for LowState {
    fn default() -> Self {
        Self {
            version: std::array::from_fn(|_| Default::default()),
            mode_pr: Default::default(),
            mode_machine: Default::default(),
            tick: Default::default(),
            imu_state: Default::default(),
            motor_state: std::array::from_fn(|_| Default::default()),
            wireless_remote: std::array::from_fn(|_| Default::default()),
            reserve: std::array::from_fn(|_| Default::default()),
            crc: Default::default(),
        }
    }
}

crate::impl_dds_type!(
    LowState, NativeLowState, "unitree_hg::msg::dds_::LowState_", LOW_STATE_INFO, LOW_STATE_MAP, {
        version: [u32; 2],
        mode_pr: u8,
        mode_machine: u8,
        tick: u32,
        imu_state: crate::protocol::idl::hg::ImuState,
        motor_state: [crate::protocol::idl::hg::MotorState; 35],
        wireless_remote: [u8; 40],
        reserve: [u32; 4],
        crc: u32,
    }
);

const MAIN_BOARD_STATE_INFO: &[u8] = include_bytes!("metadata/hg/MainBoardState.info.bin");
const MAIN_BOARD_STATE_MAP: &[u8] = include_bytes!("metadata/hg/MainBoardState.map.bin");

/// `unitree_hg::msg::dds_::MainBoardState_`，来源：`include/unitree/idl/hg/MainBoardState_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct MainBoardState {
    pub fan_state: [u16; 6],
    pub temperature: [i16; 6],
    pub value: [f32; 6],
    pub state: [u32; 6],
}

crate::impl_dds_type!(
    MainBoardState, NativeMainBoardState, "unitree_hg::msg::dds_::MainBoardState_", MAIN_BOARD_STATE_INFO, MAIN_BOARD_STATE_MAP, {
        fan_state: [u16; 6],
        temperature: [i16; 6],
        value: [f32; 6],
        state: [u32; 6],
    }
);

const MOTOR_CMD_INFO: &[u8] = include_bytes!("metadata/hg/MotorCmd.info.bin");
const MOTOR_CMD_MAP: &[u8] = include_bytes!("metadata/hg/MotorCmd.map.bin");

/// `unitree_hg::msg::dds_::MotorCmd_`，来源：`include/unitree/idl/hg/MotorCmd_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct MotorCmd {
    pub mode: u8,
    pub q: f32,
    pub dq: f32,
    pub tau: f32,
    pub kp: f32,
    pub kd: f32,
    pub reserve: u32,
}

crate::impl_dds_type!(
    MotorCmd, NativeMotorCmd, "unitree_hg::msg::dds_::MotorCmd_", MOTOR_CMD_INFO, MOTOR_CMD_MAP, {
        mode: u8,
        q: f32,
        dq: f32,
        tau: f32,
        kp: f32,
        kd: f32,
        reserve: u32,
    }
);

const MOTOR_STATE_INFO: &[u8] = include_bytes!("metadata/hg/MotorState.info.bin");
const MOTOR_STATE_MAP: &[u8] = include_bytes!("metadata/hg/MotorState.map.bin");

/// `unitree_hg::msg::dds_::MotorState_`，来源：`include/unitree/idl/hg/MotorState_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct MotorState {
    pub mode: u8,
    pub q: f32,
    pub dq: f32,
    pub ddq: f32,
    pub tau_est: f32,
    pub temperature: [i16; 2],
    pub vol: f32,
    pub sensor: [u32; 2],
    pub motorstate: u32,
    pub reserve: [u32; 4],
}

crate::impl_dds_type!(
    MotorState, NativeMotorState, "unitree_hg::msg::dds_::MotorState_", MOTOR_STATE_INFO, MOTOR_STATE_MAP, {
        mode: u8,
        q: f32,
        dq: f32,
        ddq: f32,
        tau_est: f32,
        temperature: [i16; 2],
        vol: f32,
        sensor: [u32; 2],
        motorstate: u32,
        reserve: [u32; 4],
    }
);

const PRESS_SENSOR_STATE_INFO: &[u8] = include_bytes!("metadata/hg/PressSensorState.info.bin");
const PRESS_SENSOR_STATE_MAP: &[u8] = include_bytes!("metadata/hg/PressSensorState.map.bin");

/// `unitree_hg::msg::dds_::PressSensorState_`，来源：`include/unitree/idl/hg/PressSensorState_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct PressSensorState {
    pub pressure: [f32; 12],
    pub temperature: [f32; 12],
    pub lost: u32,
    pub reserve: u32,
}

crate::impl_dds_type!(
    PressSensorState, NativePressSensorState, "unitree_hg::msg::dds_::PressSensorState_", PRESS_SENSOR_STATE_INFO, PRESS_SENSOR_STATE_MAP, {
        pressure: [f32; 12],
        temperature: [f32; 12],
        lost: u32,
        reserve: u32,
    }
);

const SPORT_MODE_STATE_INFO: &[u8] = include_bytes!("metadata/hg/SportModeState.info.bin");
const SPORT_MODE_STATE_MAP: &[u8] = include_bytes!("metadata/hg/SportModeState.map.bin");

/// `unitree_hg::msg::dds_::SportModeState_`，来源：`include/unitree/idl/hg/SportModeState_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct SportModeState {
    pub fsm_id: u32,
    pub fsm_mode: u32,
    pub task_id: u32,
    pub task_time: f32,
}

crate::impl_dds_type!(
    SportModeState, NativeSportModeState, "unitree_hg::msg::dds_::SportModeState_", SPORT_MODE_STATE_INFO, SPORT_MODE_STATE_MAP, {
        fsm_id: u32,
        fsm_mode: u32,
        task_id: u32,
        task_time: f32,
    }
);

#[cfg(test)]
mod tests {
    use super::AgvBmsState;
    use super::BmsCmd;
    use super::BmsState;
    use super::HandCmd;
    use super::HandState;
    use super::ImuState;
    use super::LowCmd;
    use super::LowState;
    use super::MainBoardState;
    use super::MotorCmd;
    use super::MotorState;
    use super::PressSensorState;
    use super::SportModeState;
    use crate::protocol::idl::test_support::Sample;
    use crate::protocol::idl::test_support::check;

    impl Sample for AgvBmsState {
        fn sample(seed: &mut u64) -> Self {
            Self {
                software_version: Sample::sample(seed),
                battery_percentage: Sample::sample(seed),
                current: Sample::sample(seed),
                temperature: Sample::sample(seed),
                docking_status: Sample::sample(seed),
                is_charging: Sample::sample(seed),
                is_dc_connected: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn agv_bms_state_cpp_wire_contract() {
        check::<AgvBmsState>(
            "unitree_hg::msg::dds_::AgvBmsState_",
            include_bytes!("fixtures/hg/AgvBmsState.cdr"),
        );
    }

    impl Sample for BmsCmd {
        fn sample(seed: &mut u64) -> Self {
            Self {
                cmd: Sample::sample(seed),
                reserve: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn bms_cmd_cpp_wire_contract() {
        check::<BmsCmd>(
            "unitree_hg::msg::dds_::BmsCmd_",
            include_bytes!("fixtures/hg/BmsCmd.cdr"),
        );
    }

    impl Sample for BmsState {
        fn sample(seed: &mut u64) -> Self {
            Self {
                version_high: Sample::sample(seed),
                version_low: Sample::sample(seed),
                r#fn: Sample::sample(seed),
                cell_vol: Sample::sample(seed),
                bmsvoltage: Sample::sample(seed),
                current: Sample::sample(seed),
                soc: Sample::sample(seed),
                soh: Sample::sample(seed),
                temperature: Sample::sample(seed),
                cycle: Sample::sample(seed),
                manufacturer_date: Sample::sample(seed),
                bmsstate: Sample::sample(seed),
                reserve: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn bms_state_cpp_wire_contract() {
        check::<BmsState>(
            "unitree_hg::msg::dds_::BmsState_",
            include_bytes!("fixtures/hg/BmsState.cdr"),
        );
    }

    impl Sample for HandCmd {
        fn sample(seed: &mut u64) -> Self {
            Self {
                motor_cmd: Sample::sample(seed),
                reserve: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn hand_cmd_cpp_wire_contract() {
        check::<HandCmd>(
            "unitree_hg::msg::dds_::HandCmd_",
            include_bytes!("fixtures/hg/HandCmd.cdr"),
        );
    }

    impl Sample for HandState {
        fn sample(seed: &mut u64) -> Self {
            Self {
                motor_state: Sample::sample(seed),
                press_sensor_state: Sample::sample(seed),
                imu_state: Sample::sample(seed),
                power_v: Sample::sample(seed),
                power_a: Sample::sample(seed),
                system_v: Sample::sample(seed),
                device_v: Sample::sample(seed),
                error: Sample::sample(seed),
                reserve: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn hand_state_cpp_wire_contract() {
        check::<HandState>(
            "unitree_hg::msg::dds_::HandState_",
            include_bytes!("fixtures/hg/HandState.cdr"),
        );
    }

    impl Sample for ImuState {
        fn sample(seed: &mut u64) -> Self {
            Self {
                quaternion: Sample::sample(seed),
                gyroscope: Sample::sample(seed),
                accelerometer: Sample::sample(seed),
                rpy: Sample::sample(seed),
                temperature: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn imu_state_cpp_wire_contract() {
        check::<ImuState>(
            "unitree_hg::msg::dds_::IMUState_",
            include_bytes!("fixtures/hg/ImuState.cdr"),
        );
    }

    impl Sample for LowCmd {
        fn sample(seed: &mut u64) -> Self {
            Self {
                mode_pr: Sample::sample(seed),
                mode_machine: Sample::sample(seed),
                motor_cmd: Sample::sample(seed),
                reserve: Sample::sample(seed),
                crc: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn low_cmd_cpp_wire_contract() {
        check::<LowCmd>(
            "unitree_hg::msg::dds_::LowCmd_",
            include_bytes!("fixtures/hg/LowCmd.cdr"),
        );
    }

    impl Sample for LowState {
        fn sample(seed: &mut u64) -> Self {
            Self {
                version: Sample::sample(seed),
                mode_pr: Sample::sample(seed),
                mode_machine: Sample::sample(seed),
                tick: Sample::sample(seed),
                imu_state: Sample::sample(seed),
                motor_state: Sample::sample(seed),
                wireless_remote: Sample::sample(seed),
                reserve: Sample::sample(seed),
                crc: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn low_state_cpp_wire_contract() {
        check::<LowState>(
            "unitree_hg::msg::dds_::LowState_",
            include_bytes!("fixtures/hg/LowState.cdr"),
        );
    }

    impl Sample for MainBoardState {
        fn sample(seed: &mut u64) -> Self {
            Self {
                fan_state: Sample::sample(seed),
                temperature: Sample::sample(seed),
                value: Sample::sample(seed),
                state: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn main_board_state_cpp_wire_contract() {
        check::<MainBoardState>(
            "unitree_hg::msg::dds_::MainBoardState_",
            include_bytes!("fixtures/hg/MainBoardState.cdr"),
        );
    }

    impl Sample for MotorCmd {
        fn sample(seed: &mut u64) -> Self {
            Self {
                mode: Sample::sample(seed),
                q: Sample::sample(seed),
                dq: Sample::sample(seed),
                tau: Sample::sample(seed),
                kp: Sample::sample(seed),
                kd: Sample::sample(seed),
                reserve: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn motor_cmd_cpp_wire_contract() {
        check::<MotorCmd>(
            "unitree_hg::msg::dds_::MotorCmd_",
            include_bytes!("fixtures/hg/MotorCmd.cdr"),
        );
    }

    impl Sample for MotorState {
        fn sample(seed: &mut u64) -> Self {
            Self {
                mode: Sample::sample(seed),
                q: Sample::sample(seed),
                dq: Sample::sample(seed),
                ddq: Sample::sample(seed),
                tau_est: Sample::sample(seed),
                temperature: Sample::sample(seed),
                vol: Sample::sample(seed),
                sensor: Sample::sample(seed),
                motorstate: Sample::sample(seed),
                reserve: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn motor_state_cpp_wire_contract() {
        check::<MotorState>(
            "unitree_hg::msg::dds_::MotorState_",
            include_bytes!("fixtures/hg/MotorState.cdr"),
        );
    }

    impl Sample for PressSensorState {
        fn sample(seed: &mut u64) -> Self {
            Self {
                pressure: Sample::sample(seed),
                temperature: Sample::sample(seed),
                lost: Sample::sample(seed),
                reserve: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn press_sensor_state_cpp_wire_contract() {
        check::<PressSensorState>(
            "unitree_hg::msg::dds_::PressSensorState_",
            include_bytes!("fixtures/hg/PressSensorState.cdr"),
        );
    }

    impl Sample for SportModeState {
        fn sample(seed: &mut u64) -> Self {
            Self {
                fsm_id: Sample::sample(seed),
                fsm_mode: Sample::sample(seed),
                task_id: Sample::sample(seed),
                task_time: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn sport_mode_state_cpp_wire_contract() {
        check::<SportModeState>(
            "unitree_hg::msg::dds_::SportModeState_",
            include_bytes!("fixtures/hg/SportModeState.cdr"),
        );
    }

    #[tokio::test]
    async fn cpp_metadata_creates_native_topics() {
        let factory =
            crate::transport::test_support::factory(223, crate::transport::ChannelQos::default())
                .await;
        crate::protocol::idl::test_support::native_roundtrip::<AgvBmsState>(
            &factory,
            "sdk2_schema_hg_AgvBmsState",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<BmsCmd>(
            &factory,
            "sdk2_schema_hg_BmsCmd",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<BmsState>(
            &factory,
            "sdk2_schema_hg_BmsState",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<HandCmd>(
            &factory,
            "sdk2_schema_hg_HandCmd",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<HandState>(
            &factory,
            "sdk2_schema_hg_HandState",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<ImuState>(
            &factory,
            "sdk2_schema_hg_ImuState",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<LowCmd>(
            &factory,
            "sdk2_schema_hg_LowCmd",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<LowState>(
            &factory,
            "sdk2_schema_hg_LowState",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<MainBoardState>(
            &factory,
            "sdk2_schema_hg_MainBoardState",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<MotorCmd>(
            &factory,
            "sdk2_schema_hg_MotorCmd",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<MotorState>(
            &factory,
            "sdk2_schema_hg_MotorState",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<PressSensorState>(
            &factory,
            "sdk2_schema_hg_PressSensorState",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<SportModeState>(
            &factory,
            "sdk2_schema_hg_SportModeState",
        )
        .await;
        factory.close().await.unwrap();
    }
}
