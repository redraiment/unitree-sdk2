//! 与上游 C++ IDL 一致的 DDS 消息声明。
//! 使用 `python3 bin/generate_idl.py --cpp ../unitree_sdk2` 重新生成。

const AUDIO_DATA_INFO: &[u8] = include_bytes!("metadata/go2/AudioData.info.bin");
const AUDIO_DATA_MAP: &[u8] = include_bytes!("metadata/go2/AudioData.map.bin");

/// `unitree_go::msg::dds_::AudioData_`，来源：`include/unitree/idl/go2/AudioData_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct AudioData {
    pub time_frame: u64,
    pub data: Vec<u8>,
}

crate::impl_dds_type!(
    AudioData, NativeAudioData, "unitree_go::msg::dds_::AudioData_", AUDIO_DATA_INFO, AUDIO_DATA_MAP, {
        time_frame: u64,
        data: Vec<u8>,
    }
);

const BMS_CMD_INFO: &[u8] = include_bytes!("metadata/go2/BmsCmd.info.bin");
const BMS_CMD_MAP: &[u8] = include_bytes!("metadata/go2/BmsCmd.map.bin");

/// `unitree_go::msg::dds_::BmsCmd_`，来源：`include/unitree/idl/go2/BmsCmd_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct BmsCmd {
    pub off: u8,
    pub reserve: [u8; 3],
}

crate::impl_dds_type!(
    BmsCmd, NativeBmsCmd, "unitree_go::msg::dds_::BmsCmd_", BMS_CMD_INFO, BMS_CMD_MAP, {
        off: u8,
        reserve: [u8; 3],
    }
);

const BMS_STATE_INFO: &[u8] = include_bytes!("metadata/go2/BmsState.info.bin");
const BMS_STATE_MAP: &[u8] = include_bytes!("metadata/go2/BmsState.map.bin");

/// `unitree_go::msg::dds_::BmsState_`，来源：`include/unitree/idl/go2/BmsState_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct BmsState {
    pub version_high: u8,
    pub version_low: u8,
    pub status: u8,
    pub soc: u8,
    pub current: i32,
    pub cycle: u16,
    pub bq_ntc: [u8; 2],
    pub mcu_ntc: [u8; 2],
    pub cell_vol: [u16; 15],
}

crate::impl_dds_type!(
    BmsState, NativeBmsState, "unitree_go::msg::dds_::BmsState_", BMS_STATE_INFO, BMS_STATE_MAP, {
        version_high: u8,
        version_low: u8,
        status: u8,
        soc: u8,
        current: i32,
        cycle: u16,
        bq_ntc: [u8; 2],
        mcu_ntc: [u8; 2],
        cell_vol: [u16; 15],
    }
);

const CONFIG_CHANGE_STATUS_INFO: &[u8] = include_bytes!("metadata/go2/ConfigChangeStatus.info.bin");
const CONFIG_CHANGE_STATUS_MAP: &[u8] = include_bytes!("metadata/go2/ConfigChangeStatus.map.bin");

/// `unitree_go::msg::dds_::ConfigChangeStatus_`，来源：`include/unitree/idl/go2/ConfigChangeStatus_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ConfigChangeStatus {
    pub name: String,
    pub content: String,
}

crate::impl_dds_type!(
    ConfigChangeStatus, NativeConfigChangeStatus, "unitree_go::msg::dds_::ConfigChangeStatus_", CONFIG_CHANGE_STATUS_INFO, CONFIG_CHANGE_STATUS_MAP, {
        name: String,
        content: String,
    }
);

const ERROR_INFO: &[u8] = include_bytes!("metadata/go2/Error.info.bin");
const ERROR_MAP: &[u8] = include_bytes!("metadata/go2/Error.map.bin");

/// `unitree_go::msg::dds_::Error_`，来源：`include/unitree/idl/go2/Error_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Error {
    pub source: u32,
    pub state: u32,
}

crate::impl_dds_type!(
    Error, NativeError, "unitree_go::msg::dds_::Error_", ERROR_INFO, ERROR_MAP, {
        source: u32,
        state: u32,
    }
);

const GO2_FRONT_VIDEO_DATA_INFO: &[u8] = include_bytes!("metadata/go2/Go2FrontVideoData.info.bin");
const GO2_FRONT_VIDEO_DATA_MAP: &[u8] = include_bytes!("metadata/go2/Go2FrontVideoData.map.bin");

/// `unitree_go::msg::dds_::Go2FrontVideoData_`，来源：`include/unitree/idl/go2/Go2FrontVideoData_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Go2FrontVideoData {
    pub time_frame: u64,
    pub video720p: Vec<u8>,
    pub video360p: Vec<u8>,
    pub video180p: Vec<u8>,
}

crate::impl_dds_type!(
    Go2FrontVideoData, NativeGo2FrontVideoData, "unitree_go::msg::dds_::Go2FrontVideoData_", GO2_FRONT_VIDEO_DATA_INFO, GO2_FRONT_VIDEO_DATA_MAP, {
        time_frame: u64,
        video720p: Vec<u8>,
        video360p: Vec<u8>,
        video180p: Vec<u8>,
    }
);

const HEIGHT_MAP_INFO: &[u8] = include_bytes!("metadata/go2/HeightMap.info.bin");
const HEIGHT_MAP_MAP: &[u8] = include_bytes!("metadata/go2/HeightMap.map.bin");

/// `unitree_go::msg::dds_::HeightMap_`，来源：`include/unitree/idl/go2/HeightMap_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct HeightMap {
    pub stamp: f64,
    pub frame_id: String,
    pub resolution: f32,
    pub width: u32,
    pub height: u32,
    pub origin: [f32; 2],
    pub data: Vec<f32>,
}

crate::impl_dds_type!(
    HeightMap, NativeHeightMap, "unitree_go::msg::dds_::HeightMap_", HEIGHT_MAP_INFO, HEIGHT_MAP_MAP, {
        stamp: f64,
        frame_id: String,
        resolution: f32,
        width: u32,
        height: u32,
        origin: [f32; 2],
        data: Vec<f32>,
    }
);

const IMU_STATE_INFO: &[u8] = include_bytes!("metadata/go2/ImuState.info.bin");
const IMU_STATE_MAP: &[u8] = include_bytes!("metadata/go2/ImuState.map.bin");

/// `unitree_go::msg::dds_::IMUState_`，来源：`include/unitree/idl/go2/IMUState_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ImuState {
    pub quaternion: [f32; 4],
    pub gyroscope: [f32; 3],
    pub accelerometer: [f32; 3],
    pub rpy: [f32; 3],
    pub temperature: u8,
}

crate::impl_dds_type!(
    ImuState, NativeImuState, "unitree_go::msg::dds_::IMUState_", IMU_STATE_INFO, IMU_STATE_MAP, {
        quaternion: [f32; 4],
        gyroscope: [f32; 3],
        accelerometer: [f32; 3],
        rpy: [f32; 3],
        temperature: u8,
    }
);

const INTERFACE_CONFIG_INFO: &[u8] = include_bytes!("metadata/go2/InterfaceConfig.info.bin");
const INTERFACE_CONFIG_MAP: &[u8] = include_bytes!("metadata/go2/InterfaceConfig.map.bin");

/// `unitree_go::msg::dds_::InterfaceConfig_`，来源：`include/unitree/idl/go2/InterfaceConfig_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct InterfaceConfig {
    pub mode: u8,
    pub value: u8,
    pub reserve: [u8; 2],
}

crate::impl_dds_type!(
    InterfaceConfig, NativeInterfaceConfig, "unitree_go::msg::dds_::InterfaceConfig_", INTERFACE_CONFIG_INFO, INTERFACE_CONFIG_MAP, {
        mode: u8,
        value: u8,
        reserve: [u8; 2],
    }
);

const LIDAR_STATE_INFO: &[u8] = include_bytes!("metadata/go2/LidarState.info.bin");
const LIDAR_STATE_MAP: &[u8] = include_bytes!("metadata/go2/LidarState.map.bin");

/// `unitree_go::msg::dds_::LidarState_`，来源：`include/unitree/idl/go2/LidarState_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct LidarState {
    pub stamp: f64,
    pub firmware_version: String,
    pub software_version: String,
    pub sdk_version: String,
    pub sys_rotation_speed: f32,
    pub com_rotation_speed: f32,
    pub error_state: u8,
    pub dirty_percentage: u8,
    pub cloud_frequency: f32,
    pub cloud_packet_loss_rate: f32,
    pub cloud_size: u32,
    pub cloud_scan_num: u32,
    pub imu_frequency: f32,
    pub imu_packet_loss_rate: f32,
    pub imu_rpy: [f32; 3],
    pub serial_recv_stamp: f64,
    pub serial_buffer_size: u32,
    pub serial_buffer_read: u32,
}

crate::impl_dds_type!(
    LidarState, NativeLidarState, "unitree_go::msg::dds_::LidarState_", LIDAR_STATE_INFO, LIDAR_STATE_MAP, {
        stamp: f64,
        firmware_version: String,
        software_version: String,
        sdk_version: String,
        sys_rotation_speed: f32,
        com_rotation_speed: f32,
        error_state: u8,
        dirty_percentage: u8,
        cloud_frequency: f32,
        cloud_packet_loss_rate: f32,
        cloud_size: u32,
        cloud_scan_num: u32,
        imu_frequency: f32,
        imu_packet_loss_rate: f32,
        imu_rpy: [f32; 3],
        serial_recv_stamp: f64,
        serial_buffer_size: u32,
        serial_buffer_read: u32,
    }
);

const LOW_CMD_INFO: &[u8] = include_bytes!("metadata/go2/LowCmd.info.bin");
const LOW_CMD_MAP: &[u8] = include_bytes!("metadata/go2/LowCmd.map.bin");

/// `unitree_go::msg::dds_::LowCmd_`，来源：`include/unitree/idl/go2/LowCmd_.hpp`。
#[derive(Clone, Debug, PartialEq)]
pub struct LowCmd {
    pub head: [u8; 2],
    pub level_flag: u8,
    pub frame_reserve: u8,
    pub sn: [u32; 2],
    pub version: [u32; 2],
    pub bandwidth: u16,
    pub motor_cmd: [crate::protocol::idl::go2::MotorCmd; 20],
    pub bms_cmd: crate::protocol::idl::go2::BmsCmd,
    pub wireless_remote: [u8; 40],
    pub led: [u8; 12],
    pub fan: [u8; 2],
    pub gpio: u8,
    pub reserve: u32,
    pub crc: u32,
}

impl Default for LowCmd {
    fn default() -> Self {
        Self {
            head: std::array::from_fn(|_| Default::default()),
            level_flag: Default::default(),
            frame_reserve: Default::default(),
            sn: std::array::from_fn(|_| Default::default()),
            version: std::array::from_fn(|_| Default::default()),
            bandwidth: Default::default(),
            motor_cmd: std::array::from_fn(|_| Default::default()),
            bms_cmd: Default::default(),
            wireless_remote: std::array::from_fn(|_| Default::default()),
            led: std::array::from_fn(|_| Default::default()),
            fan: std::array::from_fn(|_| Default::default()),
            gpio: Default::default(),
            reserve: Default::default(),
            crc: Default::default(),
        }
    }
}

crate::impl_dds_type!(
    LowCmd, NativeLowCmd, "unitree_go::msg::dds_::LowCmd_", LOW_CMD_INFO, LOW_CMD_MAP, {
        head: [u8; 2],
        level_flag: u8,
        frame_reserve: u8,
        sn: [u32; 2],
        version: [u32; 2],
        bandwidth: u16,
        motor_cmd: [crate::protocol::idl::go2::MotorCmd; 20],
        bms_cmd: crate::protocol::idl::go2::BmsCmd,
        wireless_remote: [u8; 40],
        led: [u8; 12],
        fan: [u8; 2],
        gpio: u8,
        reserve: u32,
        crc: u32,
    }
);

const LOW_STATE_INFO: &[u8] = include_bytes!("metadata/go2/LowState.info.bin");
const LOW_STATE_MAP: &[u8] = include_bytes!("metadata/go2/LowState.map.bin");

/// `unitree_go::msg::dds_::LowState_`，来源：`include/unitree/idl/go2/LowState_.hpp`。
#[derive(Clone, Debug, PartialEq)]
pub struct LowState {
    pub head: [u8; 2],
    pub level_flag: u8,
    pub frame_reserve: u8,
    pub sn: [u32; 2],
    pub version: [u32; 2],
    pub bandwidth: u16,
    pub imu_state: crate::protocol::idl::go2::ImuState,
    pub motor_state: [crate::protocol::idl::go2::MotorState; 20],
    pub bms_state: crate::protocol::idl::go2::BmsState,
    pub foot_force: [i16; 4],
    pub foot_force_est: [i16; 4],
    pub tick: u32,
    pub wireless_remote: [u8; 40],
    pub bit_flag: u8,
    pub adc_reel: f32,
    pub temperature_ntc1: u8,
    pub temperature_ntc2: u8,
    pub power_v: f32,
    pub power_a: f32,
    pub fan_frequency: [u16; 4],
    pub reserve: u32,
    pub crc: u32,
}

impl Default for LowState {
    fn default() -> Self {
        Self {
            head: std::array::from_fn(|_| Default::default()),
            level_flag: Default::default(),
            frame_reserve: Default::default(),
            sn: std::array::from_fn(|_| Default::default()),
            version: std::array::from_fn(|_| Default::default()),
            bandwidth: Default::default(),
            imu_state: Default::default(),
            motor_state: std::array::from_fn(|_| Default::default()),
            bms_state: Default::default(),
            foot_force: std::array::from_fn(|_| Default::default()),
            foot_force_est: std::array::from_fn(|_| Default::default()),
            tick: Default::default(),
            wireless_remote: std::array::from_fn(|_| Default::default()),
            bit_flag: Default::default(),
            adc_reel: Default::default(),
            temperature_ntc1: Default::default(),
            temperature_ntc2: Default::default(),
            power_v: Default::default(),
            power_a: Default::default(),
            fan_frequency: std::array::from_fn(|_| Default::default()),
            reserve: Default::default(),
            crc: Default::default(),
        }
    }
}

crate::impl_dds_type!(
    LowState, NativeLowState, "unitree_go::msg::dds_::LowState_", LOW_STATE_INFO, LOW_STATE_MAP, {
        head: [u8; 2],
        level_flag: u8,
        frame_reserve: u8,
        sn: [u32; 2],
        version: [u32; 2],
        bandwidth: u16,
        imu_state: crate::protocol::idl::go2::ImuState,
        motor_state: [crate::protocol::idl::go2::MotorState; 20],
        bms_state: crate::protocol::idl::go2::BmsState,
        foot_force: [i16; 4],
        foot_force_est: [i16; 4],
        tick: u32,
        wireless_remote: [u8; 40],
        bit_flag: u8,
        adc_reel: f32,
        temperature_ntc1: u8,
        temperature_ntc2: u8,
        power_v: f32,
        power_a: f32,
        fan_frequency: [u16; 4],
        reserve: u32,
        crc: u32,
    }
);

const MOTOR_CMD_INFO: &[u8] = include_bytes!("metadata/go2/MotorCmd.info.bin");
const MOTOR_CMD_MAP: &[u8] = include_bytes!("metadata/go2/MotorCmd.map.bin");

/// `unitree_go::msg::dds_::MotorCmd_`，来源：`include/unitree/idl/go2/MotorCmd_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct MotorCmd {
    pub mode: u8,
    pub q: f32,
    pub dq: f32,
    pub tau: f32,
    pub kp: f32,
    pub kd: f32,
    pub reserve: [u32; 3],
}

crate::impl_dds_type!(
    MotorCmd, NativeMotorCmd, "unitree_go::msg::dds_::MotorCmd_", MOTOR_CMD_INFO, MOTOR_CMD_MAP, {
        mode: u8,
        q: f32,
        dq: f32,
        tau: f32,
        kp: f32,
        kd: f32,
        reserve: [u32; 3],
    }
);

const MOTOR_CMDS_INFO: &[u8] = include_bytes!("metadata/go2/MotorCmds.info.bin");
const MOTOR_CMDS_MAP: &[u8] = include_bytes!("metadata/go2/MotorCmds.map.bin");

/// `unitree_go::msg::dds_::MotorCmds_`，来源：`include/unitree/idl/go2/MotorCmds_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct MotorCmds {
    pub cmds: Vec<crate::protocol::idl::go2::MotorCmd>,
}

crate::impl_dds_type!(
    MotorCmds, NativeMotorCmds, "unitree_go::msg::dds_::MotorCmds_", MOTOR_CMDS_INFO, MOTOR_CMDS_MAP, {
        cmds: Vec<crate::protocol::idl::go2::MotorCmd>,
    }
);

const MOTOR_STATE_INFO: &[u8] = include_bytes!("metadata/go2/MotorState.info.bin");
const MOTOR_STATE_MAP: &[u8] = include_bytes!("metadata/go2/MotorState.map.bin");

/// `unitree_go::msg::dds_::MotorState_`，来源：`include/unitree/idl/go2/MotorState_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct MotorState {
    pub mode: u8,
    pub q: f32,
    pub dq: f32,
    pub ddq: f32,
    pub tau_est: f32,
    pub q_raw: f32,
    pub dq_raw: f32,
    pub ddq_raw: f32,
    pub temperature: u8,
    pub lost: u32,
    pub reserve: [u32; 2],
}

crate::impl_dds_type!(
    MotorState, NativeMotorState, "unitree_go::msg::dds_::MotorState_", MOTOR_STATE_INFO, MOTOR_STATE_MAP, {
        mode: u8,
        q: f32,
        dq: f32,
        ddq: f32,
        tau_est: f32,
        q_raw: f32,
        dq_raw: f32,
        ddq_raw: f32,
        temperature: u8,
        lost: u32,
        reserve: [u32; 2],
    }
);

const MOTOR_STATES_INFO: &[u8] = include_bytes!("metadata/go2/MotorStates.info.bin");
const MOTOR_STATES_MAP: &[u8] = include_bytes!("metadata/go2/MotorStates.map.bin");

/// `unitree_go::msg::dds_::MotorStates_`，来源：`include/unitree/idl/go2/MotorStates_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct MotorStates {
    pub states: Vec<crate::protocol::idl::go2::MotorState>,
}

crate::impl_dds_type!(
    MotorStates, NativeMotorStates, "unitree_go::msg::dds_::MotorStates_", MOTOR_STATES_INFO, MOTOR_STATES_MAP, {
        states: Vec<crate::protocol::idl::go2::MotorState>,
    }
);

const PATH_POINT_INFO: &[u8] = include_bytes!("metadata/go2/PathPoint.info.bin");
const PATH_POINT_MAP: &[u8] = include_bytes!("metadata/go2/PathPoint.map.bin");

/// `unitree_go::msg::dds_::PathPoint_`，来源：`include/unitree/idl/go2/PathPoint_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct PathPoint {
    pub t_from_start: f32,
    pub x: f32,
    pub y: f32,
    pub yaw: f32,
    pub vx: f32,
    pub vy: f32,
    pub vyaw: f32,
}

crate::impl_dds_type!(
    PathPoint, NativePathPoint, "unitree_go::msg::dds_::PathPoint_", PATH_POINT_INFO, PATH_POINT_MAP, {
        t_from_start: f32,
        x: f32,
        y: f32,
        yaw: f32,
        vx: f32,
        vy: f32,
        vyaw: f32,
    }
);

const REQ_INFO: &[u8] = include_bytes!("metadata/go2/Req.info.bin");
const REQ_MAP: &[u8] = include_bytes!("metadata/go2/Req.map.bin");

/// `unitree_go::msg::dds_::Req_`，来源：`include/unitree/idl/go2/Req_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Req {
    pub uuid: String,
    pub body: String,
}

crate::impl_dds_type!(
    Req, NativeReq, "unitree_go::msg::dds_::Req_", REQ_INFO, REQ_MAP, {
        uuid: String,
        body: String,
    }
);

const RES_INFO: &[u8] = include_bytes!("metadata/go2/Res.info.bin");
const RES_MAP: &[u8] = include_bytes!("metadata/go2/Res.map.bin");

/// `unitree_go::msg::dds_::Res_`，来源：`include/unitree/idl/go2/Res_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Res {
    pub uuid: String,
    pub data: Vec<u8>,
    pub body: String,
}

crate::impl_dds_type!(
    Res, NativeRes, "unitree_go::msg::dds_::Res_", RES_INFO, RES_MAP, {
        uuid: String,
        data: Vec<u8>,
        body: String,
    }
);

const SPORT_MODE_CMD_INFO: &[u8] = include_bytes!("metadata/go2/SportModeCmd.info.bin");
const SPORT_MODE_CMD_MAP: &[u8] = include_bytes!("metadata/go2/SportModeCmd.map.bin");

/// `unitree_go::msg::dds_::SportModeCmd_`，来源：`include/unitree/idl/go2/SportModeCmd_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct SportModeCmd {
    pub mode: u8,
    pub gait_type: u8,
    pub speed_level: u8,
    pub foot_raise_height: f32,
    pub body_height: f32,
    pub position: [f32; 2],
    pub euler: [f32; 3],
    pub velocity: [f32; 2],
    pub yaw_speed: f32,
    pub bms_cmd: crate::protocol::idl::go2::BmsCmd,
    pub path_point: [crate::protocol::idl::go2::PathPoint; 30],
}

crate::impl_dds_type!(
    SportModeCmd, NativeSportModeCmd, "unitree_go::msg::dds_::SportModeCmd_", SPORT_MODE_CMD_INFO, SPORT_MODE_CMD_MAP, {
        mode: u8,
        gait_type: u8,
        speed_level: u8,
        foot_raise_height: f32,
        body_height: f32,
        position: [f32; 2],
        euler: [f32; 3],
        velocity: [f32; 2],
        yaw_speed: f32,
        bms_cmd: crate::protocol::idl::go2::BmsCmd,
        path_point: [crate::protocol::idl::go2::PathPoint; 30],
    }
);

const SPORT_MODE_STATE_INFO: &[u8] = include_bytes!("metadata/go2/SportModeState.info.bin");
const SPORT_MODE_STATE_MAP: &[u8] = include_bytes!("metadata/go2/SportModeState.map.bin");

/// `unitree_go::msg::dds_::SportModeState_`，来源：`include/unitree/idl/go2/SportModeState_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct SportModeState {
    pub stamp: crate::protocol::idl::go2::TimeSpec,
    pub error_code: u32,
    pub imu_state: crate::protocol::idl::go2::ImuState,
    pub mode: u8,
    pub progress: f32,
    pub gait_type: u8,
    pub foot_raise_height: f32,
    pub position: [f32; 3],
    pub body_height: f32,
    pub velocity: [f32; 3],
    pub yaw_speed: f32,
    pub range_obstacle: [f32; 4],
    pub foot_force: [i16; 4],
    pub foot_position_body: [f32; 12],
    pub foot_speed_body: [f32; 12],
    pub path_point: [crate::protocol::idl::go2::PathPoint; 10],
}

crate::impl_dds_type!(
    SportModeState, NativeSportModeState, "unitree_go::msg::dds_::SportModeState_", SPORT_MODE_STATE_INFO, SPORT_MODE_STATE_MAP, {
        stamp: crate::protocol::idl::go2::TimeSpec,
        error_code: u32,
        imu_state: crate::protocol::idl::go2::ImuState,
        mode: u8,
        progress: f32,
        gait_type: u8,
        foot_raise_height: f32,
        position: [f32; 3],
        body_height: f32,
        velocity: [f32; 3],
        yaw_speed: f32,
        range_obstacle: [f32; 4],
        foot_force: [i16; 4],
        foot_position_body: [f32; 12],
        foot_speed_body: [f32; 12],
        path_point: [crate::protocol::idl::go2::PathPoint; 10],
    }
);

const TIME_SPEC_INFO: &[u8] = include_bytes!("metadata/go2/TimeSpec.info.bin");
const TIME_SPEC_MAP: &[u8] = include_bytes!("metadata/go2/TimeSpec.map.bin");

/// `unitree_go::msg::dds_::TimeSpec_`，来源：`include/unitree/idl/go2/TimeSpec_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct TimeSpec {
    pub sec: i32,
    pub nanosec: u32,
}

crate::impl_dds_type!(
    TimeSpec, NativeTimeSpec, "unitree_go::msg::dds_::TimeSpec_", TIME_SPEC_INFO, TIME_SPEC_MAP, {
        sec: i32,
        nanosec: u32,
    }
);

const UWB_STATE_INFO: &[u8] = include_bytes!("metadata/go2/UwbState.info.bin");
const UWB_STATE_MAP: &[u8] = include_bytes!("metadata/go2/UwbState.map.bin");

/// `unitree_go::msg::dds_::UwbState_`，来源：`include/unitree/idl/go2/UwbState_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct UwbState {
    pub version: [u8; 2],
    pub channel: u8,
    pub joy_mode: u8,
    pub orientation_est: f32,
    pub pitch_est: f32,
    pub distance_est: f32,
    pub yaw_est: f32,
    pub tag_roll: f32,
    pub tag_pitch: f32,
    pub tag_yaw: f32,
    pub base_roll: f32,
    pub base_pitch: f32,
    pub base_yaw: f32,
    pub joystick: [f32; 2],
    pub error_state: u8,
    pub buttons: u8,
    pub enabled_from_app: u8,
}

crate::impl_dds_type!(
    UwbState, NativeUwbState, "unitree_go::msg::dds_::UwbState_", UWB_STATE_INFO, UWB_STATE_MAP, {
        version: [u8; 2],
        channel: u8,
        joy_mode: u8,
        orientation_est: f32,
        pitch_est: f32,
        distance_est: f32,
        yaw_est: f32,
        tag_roll: f32,
        tag_pitch: f32,
        tag_yaw: f32,
        base_roll: f32,
        base_pitch: f32,
        base_yaw: f32,
        joystick: [f32; 2],
        error_state: u8,
        buttons: u8,
        enabled_from_app: u8,
    }
);

const UWB_SWITCH_INFO: &[u8] = include_bytes!("metadata/go2/UwbSwitch.info.bin");
const UWB_SWITCH_MAP: &[u8] = include_bytes!("metadata/go2/UwbSwitch.map.bin");

/// `unitree_go::msg::dds_::UwbSwitch_`，来源：`include/unitree/idl/go2/UwbSwitch_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct UwbSwitch {
    pub enabled: u8,
}

crate::impl_dds_type!(
    UwbSwitch, NativeUwbSwitch, "unitree_go::msg::dds_::UwbSwitch_", UWB_SWITCH_INFO, UWB_SWITCH_MAP, {
        enabled: u8,
    }
);

const VOXEL_MAP_COMPRESSED_INFO: &[u8] = include_bytes!("metadata/go2/VoxelMapCompressed.info.bin");
const VOXEL_MAP_COMPRESSED_MAP: &[u8] = include_bytes!("metadata/go2/VoxelMapCompressed.map.bin");

/// `unitree_go::msg::dds_::VoxelMapCompressed_`，来源：`include/unitree/idl/go2/VoxelMapCompressed_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct VoxelMapCompressed {
    pub stamp: f64,
    pub frame_id: String,
    pub resolution: f64,
    pub origin: [f64; 3],
    pub width: [u16; 3],
    pub src_size: u64,
    pub data: Vec<u8>,
}

crate::impl_dds_type!(
    VoxelMapCompressed, NativeVoxelMapCompressed, "unitree_go::msg::dds_::VoxelMapCompressed_", VOXEL_MAP_COMPRESSED_INFO, VOXEL_MAP_COMPRESSED_MAP, {
        stamp: f64,
        frame_id: String,
        resolution: f64,
        origin: [f64; 3],
        width: [u16; 3],
        src_size: u64,
        data: Vec<u8>,
    }
);

const WIRELESS_CONTROLLER_INFO: &[u8] = include_bytes!("metadata/go2/WirelessController.info.bin");
const WIRELESS_CONTROLLER_MAP: &[u8] = include_bytes!("metadata/go2/WirelessController.map.bin");

/// `unitree_go::msg::dds_::WirelessController_`，来源：`include/unitree/idl/go2/WirelessController_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct WirelessController {
    pub lx: f32,
    pub ly: f32,
    pub rx: f32,
    pub ry: f32,
    pub keys: u16,
}

crate::impl_dds_type!(
    WirelessController, NativeWirelessController, "unitree_go::msg::dds_::WirelessController_", WIRELESS_CONTROLLER_INFO, WIRELESS_CONTROLLER_MAP, {
        lx: f32,
        ly: f32,
        rx: f32,
        ry: f32,
        keys: u16,
    }
);

#[cfg(test)]
mod tests {
    use super::AudioData;
    use super::BmsCmd;
    use super::BmsState;
    use super::ConfigChangeStatus;
    use super::Error;
    use super::Go2FrontVideoData;
    use super::HeightMap;
    use super::ImuState;
    use super::InterfaceConfig;
    use super::LidarState;
    use super::LowCmd;
    use super::LowState;
    use super::MotorCmd;
    use super::MotorCmds;
    use super::MotorState;
    use super::MotorStates;
    use super::PathPoint;
    use super::Req;
    use super::Res;
    use super::SportModeCmd;
    use super::SportModeState;
    use super::TimeSpec;
    use super::UwbState;
    use super::UwbSwitch;
    use super::VoxelMapCompressed;
    use super::WirelessController;
    use crate::protocol::idl::test_support::Sample;
    use crate::protocol::idl::test_support::check;

    impl Sample for AudioData {
        fn sample(seed: &mut u64) -> Self {
            Self {
                time_frame: Sample::sample(seed),
                data: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn audio_data_cpp_wire_contract() {
        check::<AudioData>(
            "unitree_go::msg::dds_::AudioData_",
            include_bytes!("fixtures/go2/AudioData.cdr"),
        );
    }

    impl Sample for BmsCmd {
        fn sample(seed: &mut u64) -> Self {
            Self {
                off: Sample::sample(seed),
                reserve: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn bms_cmd_cpp_wire_contract() {
        check::<BmsCmd>(
            "unitree_go::msg::dds_::BmsCmd_",
            include_bytes!("fixtures/go2/BmsCmd.cdr"),
        );
    }

    impl Sample for BmsState {
        fn sample(seed: &mut u64) -> Self {
            Self {
                version_high: Sample::sample(seed),
                version_low: Sample::sample(seed),
                status: Sample::sample(seed),
                soc: Sample::sample(seed),
                current: Sample::sample(seed),
                cycle: Sample::sample(seed),
                bq_ntc: Sample::sample(seed),
                mcu_ntc: Sample::sample(seed),
                cell_vol: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn bms_state_cpp_wire_contract() {
        check::<BmsState>(
            "unitree_go::msg::dds_::BmsState_",
            include_bytes!("fixtures/go2/BmsState.cdr"),
        );
    }

    impl Sample for ConfigChangeStatus {
        fn sample(seed: &mut u64) -> Self {
            Self {
                name: Sample::sample(seed),
                content: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn config_change_status_cpp_wire_contract() {
        check::<ConfigChangeStatus>(
            "unitree_go::msg::dds_::ConfigChangeStatus_",
            include_bytes!("fixtures/go2/ConfigChangeStatus.cdr"),
        );
    }

    impl Sample for Error {
        fn sample(seed: &mut u64) -> Self {
            Self {
                source: Sample::sample(seed),
                state: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn error_cpp_wire_contract() {
        check::<Error>(
            "unitree_go::msg::dds_::Error_",
            include_bytes!("fixtures/go2/Error.cdr"),
        );
    }

    impl Sample for Go2FrontVideoData {
        fn sample(seed: &mut u64) -> Self {
            Self {
                time_frame: Sample::sample(seed),
                video720p: Sample::sample(seed),
                video360p: Sample::sample(seed),
                video180p: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn go2_front_video_data_cpp_wire_contract() {
        check::<Go2FrontVideoData>(
            "unitree_go::msg::dds_::Go2FrontVideoData_",
            include_bytes!("fixtures/go2/Go2FrontVideoData.cdr"),
        );
    }

    impl Sample for HeightMap {
        fn sample(seed: &mut u64) -> Self {
            Self {
                stamp: Sample::sample(seed),
                frame_id: Sample::sample(seed),
                resolution: Sample::sample(seed),
                width: Sample::sample(seed),
                height: Sample::sample(seed),
                origin: Sample::sample(seed),
                data: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn height_map_cpp_wire_contract() {
        check::<HeightMap>(
            "unitree_go::msg::dds_::HeightMap_",
            include_bytes!("fixtures/go2/HeightMap.cdr"),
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
            "unitree_go::msg::dds_::IMUState_",
            include_bytes!("fixtures/go2/ImuState.cdr"),
        );
    }

    impl Sample for InterfaceConfig {
        fn sample(seed: &mut u64) -> Self {
            Self {
                mode: Sample::sample(seed),
                value: Sample::sample(seed),
                reserve: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn interface_config_cpp_wire_contract() {
        check::<InterfaceConfig>(
            "unitree_go::msg::dds_::InterfaceConfig_",
            include_bytes!("fixtures/go2/InterfaceConfig.cdr"),
        );
    }

    impl Sample for LidarState {
        fn sample(seed: &mut u64) -> Self {
            Self {
                stamp: Sample::sample(seed),
                firmware_version: Sample::sample(seed),
                software_version: Sample::sample(seed),
                sdk_version: Sample::sample(seed),
                sys_rotation_speed: Sample::sample(seed),
                com_rotation_speed: Sample::sample(seed),
                error_state: Sample::sample(seed),
                dirty_percentage: Sample::sample(seed),
                cloud_frequency: Sample::sample(seed),
                cloud_packet_loss_rate: Sample::sample(seed),
                cloud_size: Sample::sample(seed),
                cloud_scan_num: Sample::sample(seed),
                imu_frequency: Sample::sample(seed),
                imu_packet_loss_rate: Sample::sample(seed),
                imu_rpy: Sample::sample(seed),
                serial_recv_stamp: Sample::sample(seed),
                serial_buffer_size: Sample::sample(seed),
                serial_buffer_read: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn lidar_state_cpp_wire_contract() {
        check::<LidarState>(
            "unitree_go::msg::dds_::LidarState_",
            include_bytes!("fixtures/go2/LidarState.cdr"),
        );
    }

    impl Sample for LowCmd {
        fn sample(seed: &mut u64) -> Self {
            Self {
                head: Sample::sample(seed),
                level_flag: Sample::sample(seed),
                frame_reserve: Sample::sample(seed),
                sn: Sample::sample(seed),
                version: Sample::sample(seed),
                bandwidth: Sample::sample(seed),
                motor_cmd: Sample::sample(seed),
                bms_cmd: Sample::sample(seed),
                wireless_remote: Sample::sample(seed),
                led: Sample::sample(seed),
                fan: Sample::sample(seed),
                gpio: Sample::sample(seed),
                reserve: Sample::sample(seed),
                crc: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn low_cmd_cpp_wire_contract() {
        check::<LowCmd>(
            "unitree_go::msg::dds_::LowCmd_",
            include_bytes!("fixtures/go2/LowCmd.cdr"),
        );
    }

    impl Sample for LowState {
        fn sample(seed: &mut u64) -> Self {
            Self {
                head: Sample::sample(seed),
                level_flag: Sample::sample(seed),
                frame_reserve: Sample::sample(seed),
                sn: Sample::sample(seed),
                version: Sample::sample(seed),
                bandwidth: Sample::sample(seed),
                imu_state: Sample::sample(seed),
                motor_state: Sample::sample(seed),
                bms_state: Sample::sample(seed),
                foot_force: Sample::sample(seed),
                foot_force_est: Sample::sample(seed),
                tick: Sample::sample(seed),
                wireless_remote: Sample::sample(seed),
                bit_flag: Sample::sample(seed),
                adc_reel: Sample::sample(seed),
                temperature_ntc1: Sample::sample(seed),
                temperature_ntc2: Sample::sample(seed),
                power_v: Sample::sample(seed),
                power_a: Sample::sample(seed),
                fan_frequency: Sample::sample(seed),
                reserve: Sample::sample(seed),
                crc: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn low_state_cpp_wire_contract() {
        check::<LowState>(
            "unitree_go::msg::dds_::LowState_",
            include_bytes!("fixtures/go2/LowState.cdr"),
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
            "unitree_go::msg::dds_::MotorCmd_",
            include_bytes!("fixtures/go2/MotorCmd.cdr"),
        );
    }

    impl Sample for MotorCmds {
        fn sample(seed: &mut u64) -> Self {
            Self {
                cmds: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn motor_cmds_cpp_wire_contract() {
        check::<MotorCmds>(
            "unitree_go::msg::dds_::MotorCmds_",
            include_bytes!("fixtures/go2/MotorCmds.cdr"),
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
                q_raw: Sample::sample(seed),
                dq_raw: Sample::sample(seed),
                ddq_raw: Sample::sample(seed),
                temperature: Sample::sample(seed),
                lost: Sample::sample(seed),
                reserve: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn motor_state_cpp_wire_contract() {
        check::<MotorState>(
            "unitree_go::msg::dds_::MotorState_",
            include_bytes!("fixtures/go2/MotorState.cdr"),
        );
    }

    impl Sample for MotorStates {
        fn sample(seed: &mut u64) -> Self {
            Self {
                states: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn motor_states_cpp_wire_contract() {
        check::<MotorStates>(
            "unitree_go::msg::dds_::MotorStates_",
            include_bytes!("fixtures/go2/MotorStates.cdr"),
        );
    }

    impl Sample for PathPoint {
        fn sample(seed: &mut u64) -> Self {
            Self {
                t_from_start: Sample::sample(seed),
                x: Sample::sample(seed),
                y: Sample::sample(seed),
                yaw: Sample::sample(seed),
                vx: Sample::sample(seed),
                vy: Sample::sample(seed),
                vyaw: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn path_point_cpp_wire_contract() {
        check::<PathPoint>(
            "unitree_go::msg::dds_::PathPoint_",
            include_bytes!("fixtures/go2/PathPoint.cdr"),
        );
    }

    impl Sample for Req {
        fn sample(seed: &mut u64) -> Self {
            Self {
                uuid: Sample::sample(seed),
                body: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn req_cpp_wire_contract() {
        check::<Req>(
            "unitree_go::msg::dds_::Req_",
            include_bytes!("fixtures/go2/Req.cdr"),
        );
    }

    impl Sample for Res {
        fn sample(seed: &mut u64) -> Self {
            Self {
                uuid: Sample::sample(seed),
                data: Sample::sample(seed),
                body: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn res_cpp_wire_contract() {
        check::<Res>(
            "unitree_go::msg::dds_::Res_",
            include_bytes!("fixtures/go2/Res.cdr"),
        );
    }

    impl Sample for SportModeCmd {
        fn sample(seed: &mut u64) -> Self {
            Self {
                mode: Sample::sample(seed),
                gait_type: Sample::sample(seed),
                speed_level: Sample::sample(seed),
                foot_raise_height: Sample::sample(seed),
                body_height: Sample::sample(seed),
                position: Sample::sample(seed),
                euler: Sample::sample(seed),
                velocity: Sample::sample(seed),
                yaw_speed: Sample::sample(seed),
                bms_cmd: Sample::sample(seed),
                path_point: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn sport_mode_cmd_cpp_wire_contract() {
        check::<SportModeCmd>(
            "unitree_go::msg::dds_::SportModeCmd_",
            include_bytes!("fixtures/go2/SportModeCmd.cdr"),
        );
    }

    impl Sample for SportModeState {
        fn sample(seed: &mut u64) -> Self {
            Self {
                stamp: Sample::sample(seed),
                error_code: Sample::sample(seed),
                imu_state: Sample::sample(seed),
                mode: Sample::sample(seed),
                progress: Sample::sample(seed),
                gait_type: Sample::sample(seed),
                foot_raise_height: Sample::sample(seed),
                position: Sample::sample(seed),
                body_height: Sample::sample(seed),
                velocity: Sample::sample(seed),
                yaw_speed: Sample::sample(seed),
                range_obstacle: Sample::sample(seed),
                foot_force: Sample::sample(seed),
                foot_position_body: Sample::sample(seed),
                foot_speed_body: Sample::sample(seed),
                path_point: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn sport_mode_state_cpp_wire_contract() {
        check::<SportModeState>(
            "unitree_go::msg::dds_::SportModeState_",
            include_bytes!("fixtures/go2/SportModeState.cdr"),
        );
    }

    impl Sample for TimeSpec {
        fn sample(seed: &mut u64) -> Self {
            Self {
                sec: Sample::sample(seed),
                nanosec: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn time_spec_cpp_wire_contract() {
        check::<TimeSpec>(
            "unitree_go::msg::dds_::TimeSpec_",
            include_bytes!("fixtures/go2/TimeSpec.cdr"),
        );
    }

    impl Sample for UwbState {
        fn sample(seed: &mut u64) -> Self {
            Self {
                version: Sample::sample(seed),
                channel: Sample::sample(seed),
                joy_mode: Sample::sample(seed),
                orientation_est: Sample::sample(seed),
                pitch_est: Sample::sample(seed),
                distance_est: Sample::sample(seed),
                yaw_est: Sample::sample(seed),
                tag_roll: Sample::sample(seed),
                tag_pitch: Sample::sample(seed),
                tag_yaw: Sample::sample(seed),
                base_roll: Sample::sample(seed),
                base_pitch: Sample::sample(seed),
                base_yaw: Sample::sample(seed),
                joystick: Sample::sample(seed),
                error_state: Sample::sample(seed),
                buttons: Sample::sample(seed),
                enabled_from_app: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn uwb_state_cpp_wire_contract() {
        check::<UwbState>(
            "unitree_go::msg::dds_::UwbState_",
            include_bytes!("fixtures/go2/UwbState.cdr"),
        );
    }

    impl Sample for UwbSwitch {
        fn sample(seed: &mut u64) -> Self {
            Self {
                enabled: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn uwb_switch_cpp_wire_contract() {
        check::<UwbSwitch>(
            "unitree_go::msg::dds_::UwbSwitch_",
            include_bytes!("fixtures/go2/UwbSwitch.cdr"),
        );
    }

    impl Sample for VoxelMapCompressed {
        fn sample(seed: &mut u64) -> Self {
            Self {
                stamp: Sample::sample(seed),
                frame_id: Sample::sample(seed),
                resolution: Sample::sample(seed),
                origin: Sample::sample(seed),
                width: Sample::sample(seed),
                src_size: Sample::sample(seed),
                data: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn voxel_map_compressed_cpp_wire_contract() {
        check::<VoxelMapCompressed>(
            "unitree_go::msg::dds_::VoxelMapCompressed_",
            include_bytes!("fixtures/go2/VoxelMapCompressed.cdr"),
        );
    }

    impl Sample for WirelessController {
        fn sample(seed: &mut u64) -> Self {
            Self {
                lx: Sample::sample(seed),
                ly: Sample::sample(seed),
                rx: Sample::sample(seed),
                ry: Sample::sample(seed),
                keys: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn wireless_controller_cpp_wire_contract() {
        check::<WirelessController>(
            "unitree_go::msg::dds_::WirelessController_",
            include_bytes!("fixtures/go2/WirelessController.cdr"),
        );
    }

    #[tokio::test]
    async fn cpp_metadata_creates_native_topics() {
        let factory =
            crate::transport::test_support::factory(222, crate::transport::ChannelQos::default())
                .await;
        crate::protocol::idl::test_support::native_roundtrip::<AudioData>(
            &factory,
            "sdk2_schema_go2_AudioData",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<BmsCmd>(
            &factory,
            "sdk2_schema_go2_BmsCmd",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<BmsState>(
            &factory,
            "sdk2_schema_go2_BmsState",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<ConfigChangeStatus>(
            &factory,
            "sdk2_schema_go2_ConfigChangeStatus",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<Error>(
            &factory,
            "sdk2_schema_go2_Error",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<Go2FrontVideoData>(
            &factory,
            "sdk2_schema_go2_Go2FrontVideoData",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<HeightMap>(
            &factory,
            "sdk2_schema_go2_HeightMap",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<ImuState>(
            &factory,
            "sdk2_schema_go2_ImuState",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<InterfaceConfig>(
            &factory,
            "sdk2_schema_go2_InterfaceConfig",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<LidarState>(
            &factory,
            "sdk2_schema_go2_LidarState",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<LowCmd>(
            &factory,
            "sdk2_schema_go2_LowCmd",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<LowState>(
            &factory,
            "sdk2_schema_go2_LowState",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<MotorCmd>(
            &factory,
            "sdk2_schema_go2_MotorCmd",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<MotorCmds>(
            &factory,
            "sdk2_schema_go2_MotorCmds",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<MotorState>(
            &factory,
            "sdk2_schema_go2_MotorState",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<MotorStates>(
            &factory,
            "sdk2_schema_go2_MotorStates",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<PathPoint>(
            &factory,
            "sdk2_schema_go2_PathPoint",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<Req>(
            &factory,
            "sdk2_schema_go2_Req",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<Res>(
            &factory,
            "sdk2_schema_go2_Res",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<SportModeCmd>(
            &factory,
            "sdk2_schema_go2_SportModeCmd",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<SportModeState>(
            &factory,
            "sdk2_schema_go2_SportModeState",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<TimeSpec>(
            &factory,
            "sdk2_schema_go2_TimeSpec",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<UwbState>(
            &factory,
            "sdk2_schema_go2_UwbState",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<UwbSwitch>(
            &factory,
            "sdk2_schema_go2_UwbSwitch",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<VoxelMapCompressed>(
            &factory,
            "sdk2_schema_go2_VoxelMapCompressed",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<WirelessController>(
            &factory,
            "sdk2_schema_go2_WirelessController",
        )
        .await;
        factory.close().await.unwrap();
    }
}
