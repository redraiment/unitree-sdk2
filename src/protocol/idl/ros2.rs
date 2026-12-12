//! 与上游 C++ IDL 一致的 DDS 消息声明。
//! 使用 `python3 bin/generate_idl.py --cpp ../unitree_sdk2` 重新生成。

const HEADER_INFO: &[u8] = include_bytes!("metadata/ros2/Header.info.bin");
const HEADER_MAP: &[u8] = include_bytes!("metadata/ros2/Header.map.bin");

/// `std_msgs::msg::dds_::Header_`，来源：`include/unitree/idl/ros2/Header_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Header {
    pub stamp: crate::protocol::idl::ros2::Time,
    pub frame_id: String,
}

crate::impl_dds_type!(
    Header, NativeHeader, "std_msgs::msg::dds_::Header_", HEADER_INFO, HEADER_MAP, {
        stamp: crate::protocol::idl::ros2::Time,
        frame_id: String,
    }
);

const IMU_INFO: &[u8] = include_bytes!("metadata/ros2/Imu.info.bin");
const IMU_MAP: &[u8] = include_bytes!("metadata/ros2/Imu.map.bin");

/// `sensor_msgs::msg::dds_::Imu_`，来源：`include/unitree/idl/ros2/Imu_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Imu {
    pub header: crate::protocol::idl::ros2::Header,
    pub orientation: crate::protocol::idl::ros2::Quaternion,
    pub orientation_covariance: [f64; 9],
    pub angular_velocity: crate::protocol::idl::ros2::Vector3,
    pub angular_velocity_covariance: [f64; 9],
    pub linear_acceleration: crate::protocol::idl::ros2::Vector3,
    pub linear_acceleration_covariance: [f64; 9],
}

crate::impl_dds_type!(
    Imu, NativeImu, "sensor_msgs::msg::dds_::Imu_", IMU_INFO, IMU_MAP, {
        header: crate::protocol::idl::ros2::Header,
        orientation: crate::protocol::idl::ros2::Quaternion,
        orientation_covariance: [f64; 9],
        angular_velocity: crate::protocol::idl::ros2::Vector3,
        angular_velocity_covariance: [f64; 9],
        linear_acceleration: crate::protocol::idl::ros2::Vector3,
        linear_acceleration_covariance: [f64; 9],
    }
);

const MAP_META_DATA_INFO: &[u8] = include_bytes!("metadata/ros2/MapMetaData.info.bin");
const MAP_META_DATA_MAP: &[u8] = include_bytes!("metadata/ros2/MapMetaData.map.bin");

/// `nav_msgs::msg::dds_::MapMetaData_`，来源：`include/unitree/idl/ros2/MapMetaData_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct MapMetaData {
    pub map_load_time: crate::protocol::idl::ros2::Time,
    pub resolution: f32,
    pub width: u32,
    pub height: u32,
    pub origin: crate::protocol::idl::ros2::Pose,
}

crate::impl_dds_type!(
    MapMetaData, NativeMapMetaData, "nav_msgs::msg::dds_::MapMetaData_", MAP_META_DATA_INFO, MAP_META_DATA_MAP, {
        map_load_time: crate::protocol::idl::ros2::Time,
        resolution: f32,
        width: u32,
        height: u32,
        origin: crate::protocol::idl::ros2::Pose,
    }
);

const OCCUPANCY_GRID_INFO: &[u8] = include_bytes!("metadata/ros2/OccupancyGrid.info.bin");
const OCCUPANCY_GRID_MAP: &[u8] = include_bytes!("metadata/ros2/OccupancyGrid.map.bin");

/// `nav_msgs::msg::dds_::OccupancyGrid_`，来源：`include/unitree/idl/ros2/OccupancyGrid_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct OccupancyGrid {
    pub header: crate::protocol::idl::ros2::Header,
    pub info: crate::protocol::idl::ros2::MapMetaData,
    pub data: Vec<u8>,
}

crate::impl_dds_type!(
    OccupancyGrid, NativeOccupancyGrid, "nav_msgs::msg::dds_::OccupancyGrid_", OCCUPANCY_GRID_INFO, OCCUPANCY_GRID_MAP, {
        header: crate::protocol::idl::ros2::Header,
        info: crate::protocol::idl::ros2::MapMetaData,
        data: Vec<u8>,
    }
);

const ODOMETRY_INFO: &[u8] = include_bytes!("metadata/ros2/Odometry.info.bin");
const ODOMETRY_MAP: &[u8] = include_bytes!("metadata/ros2/Odometry.map.bin");

/// `nav_msgs::msg::dds_::Odometry_`，来源：`include/unitree/idl/ros2/Odometry_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Odometry {
    pub header: crate::protocol::idl::ros2::Header,
    pub child_frame_id: String,
    pub pose: crate::protocol::idl::ros2::PoseWithCovariance,
    pub twist: crate::protocol::idl::ros2::TwistWithCovariance,
}

crate::impl_dds_type!(
    Odometry, NativeOdometry, "nav_msgs::msg::dds_::Odometry_", ODOMETRY_INFO, ODOMETRY_MAP, {
        header: crate::protocol::idl::ros2::Header,
        child_frame_id: String,
        pose: crate::protocol::idl::ros2::PoseWithCovariance,
        twist: crate::protocol::idl::ros2::TwistWithCovariance,
    }
);

const POINT32_INFO: &[u8] = include_bytes!("metadata/ros2/Point32.info.bin");
const POINT32_MAP: &[u8] = include_bytes!("metadata/ros2/Point32.map.bin");

/// `geometry_msgs::msg::dds_::Point32_`，来源：`include/unitree/idl/ros2/Point32_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Point32 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

crate::impl_dds_type!(
    Point32, NativePoint32, "geometry_msgs::msg::dds_::Point32_", POINT32_INFO, POINT32_MAP, {
        x: f32,
        y: f32,
        z: f32,
    }
);

const POINT_CLOUD2_INFO: &[u8] = include_bytes!("metadata/ros2/PointCloud2.info.bin");
const POINT_CLOUD2_MAP: &[u8] = include_bytes!("metadata/ros2/PointCloud2.map.bin");

/// `sensor_msgs::msg::dds_::PointCloud2_`，来源：`include/unitree/idl/ros2/PointCloud2_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct PointCloud2 {
    pub header: crate::protocol::idl::ros2::Header,
    pub height: u32,
    pub width: u32,
    pub fields: Vec<crate::protocol::idl::ros2::PointField>,
    pub is_bigendian: bool,
    pub point_step: u32,
    pub row_step: u32,
    pub data: Vec<u8>,
    pub is_dense: bool,
}

crate::impl_dds_type!(
    PointCloud2, NativePointCloud2, "sensor_msgs::msg::dds_::PointCloud2_", POINT_CLOUD2_INFO, POINT_CLOUD2_MAP, {
        header: crate::protocol::idl::ros2::Header,
        height: u32,
        width: u32,
        fields: Vec<crate::protocol::idl::ros2::PointField>,
        is_bigendian: bool,
        point_step: u32,
        row_step: u32,
        data: Vec<u8>,
        is_dense: bool,
    }
);

const POINT_FIELD_INFO: &[u8] = include_bytes!("metadata/ros2/PointField.info.bin");
const POINT_FIELD_MAP: &[u8] = include_bytes!("metadata/ros2/PointField.map.bin");

/// `sensor_msgs::msg::dds_::PointField_`，来源：`include/unitree/idl/ros2/PointField_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct PointField {
    pub name: String,
    pub offset: u32,
    pub datatype: u8,
    pub count: u32,
}

crate::impl_dds_type!(
    PointField, NativePointField, "sensor_msgs::msg::dds_::PointField_", POINT_FIELD_INFO, POINT_FIELD_MAP, {
        name: String,
        offset: u32,
        datatype: u8,
        count: u32,
    }
);

const POINT_STAMPED_INFO: &[u8] = include_bytes!("metadata/ros2/PointStamped.info.bin");
const POINT_STAMPED_MAP: &[u8] = include_bytes!("metadata/ros2/PointStamped.map.bin");

/// `geometry_msgs::msg::dds_::PointStamped_`，来源：`include/unitree/idl/ros2/PointStamped_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct PointStamped {
    pub header: crate::protocol::idl::ros2::Header,
    pub point: crate::protocol::idl::ros2::Point,
}

crate::impl_dds_type!(
    PointStamped, NativePointStamped, "geometry_msgs::msg::dds_::PointStamped_", POINT_STAMPED_INFO, POINT_STAMPED_MAP, {
        header: crate::protocol::idl::ros2::Header,
        point: crate::protocol::idl::ros2::Point,
    }
);

const POINT_INFO: &[u8] = include_bytes!("metadata/ros2/Point.info.bin");
const POINT_MAP: &[u8] = include_bytes!("metadata/ros2/Point.map.bin");

/// `geometry_msgs::msg::dds_::Point_`，来源：`include/unitree/idl/ros2/Point_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Point {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

crate::impl_dds_type!(
    Point, NativePoint, "geometry_msgs::msg::dds_::Point_", POINT_INFO, POINT_MAP, {
        x: f64,
        y: f64,
        z: f64,
    }
);

const POSE2D_INFO: &[u8] = include_bytes!("metadata/ros2/Pose2d.info.bin");
const POSE2D_MAP: &[u8] = include_bytes!("metadata/ros2/Pose2d.map.bin");

/// `geometry_msgs::msg::dds_::Pose2D_`，来源：`include/unitree/idl/ros2/Pose2D_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Pose2d {
    pub x: f64,
    pub y: f64,
    pub theta: f64,
}

crate::impl_dds_type!(
    Pose2d, NativePose2d, "geometry_msgs::msg::dds_::Pose2D_", POSE2D_INFO, POSE2D_MAP, {
        x: f64,
        y: f64,
        theta: f64,
    }
);

const POSE_STAMPED_INFO: &[u8] = include_bytes!("metadata/ros2/PoseStamped.info.bin");
const POSE_STAMPED_MAP: &[u8] = include_bytes!("metadata/ros2/PoseStamped.map.bin");

/// `geometry_msgs::msg::dds_::PoseStamped_`，来源：`include/unitree/idl/ros2/PoseStamped_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct PoseStamped {
    pub header: crate::protocol::idl::ros2::Header,
    pub pose: crate::protocol::idl::ros2::Pose,
}

crate::impl_dds_type!(
    PoseStamped, NativePoseStamped, "geometry_msgs::msg::dds_::PoseStamped_", POSE_STAMPED_INFO, POSE_STAMPED_MAP, {
        header: crate::protocol::idl::ros2::Header,
        pose: crate::protocol::idl::ros2::Pose,
    }
);

const POSE_WITH_COVARIANCE_STAMPED_INFO: &[u8] =
    include_bytes!("metadata/ros2/PoseWithCovarianceStamped.info.bin");
const POSE_WITH_COVARIANCE_STAMPED_MAP: &[u8] =
    include_bytes!("metadata/ros2/PoseWithCovarianceStamped.map.bin");

/// `geometry_msgs::msg::dds_::PoseWithCovarianceStamped_`，来源：`include/unitree/idl/ros2/PoseWithCovarianceStamped_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct PoseWithCovarianceStamped {
    pub header: crate::protocol::idl::ros2::Header,
    pub pose: crate::protocol::idl::ros2::PoseWithCovariance,
}

crate::impl_dds_type!(
    PoseWithCovarianceStamped, NativePoseWithCovarianceStamped, "geometry_msgs::msg::dds_::PoseWithCovarianceStamped_", POSE_WITH_COVARIANCE_STAMPED_INFO, POSE_WITH_COVARIANCE_STAMPED_MAP, {
        header: crate::protocol::idl::ros2::Header,
        pose: crate::protocol::idl::ros2::PoseWithCovariance,
    }
);

const POSE_WITH_COVARIANCE_INFO: &[u8] =
    include_bytes!("metadata/ros2/PoseWithCovariance.info.bin");
const POSE_WITH_COVARIANCE_MAP: &[u8] = include_bytes!("metadata/ros2/PoseWithCovariance.map.bin");

/// `geometry_msgs::msg::dds_::PoseWithCovariance_`，来源：`include/unitree/idl/ros2/PoseWithCovariance_.hpp`。
#[derive(Clone, Debug, PartialEq)]
pub struct PoseWithCovariance {
    pub pose: crate::protocol::idl::ros2::Pose,
    pub covariance: [f64; 36],
}

impl Default for PoseWithCovariance {
    fn default() -> Self {
        Self {
            pose: Default::default(),
            covariance: std::array::from_fn(|_| Default::default()),
        }
    }
}

crate::impl_dds_type!(
    PoseWithCovariance, NativePoseWithCovariance, "geometry_msgs::msg::dds_::PoseWithCovariance_", POSE_WITH_COVARIANCE_INFO, POSE_WITH_COVARIANCE_MAP, {
        pose: crate::protocol::idl::ros2::Pose,
        covariance: [f64; 36],
    }
);

const POSE_INFO: &[u8] = include_bytes!("metadata/ros2/Pose.info.bin");
const POSE_MAP: &[u8] = include_bytes!("metadata/ros2/Pose.map.bin");

/// `geometry_msgs::msg::dds_::Pose_`，来源：`include/unitree/idl/ros2/Pose_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Pose {
    pub position: crate::protocol::idl::ros2::Point,
    pub orientation: crate::protocol::idl::ros2::Quaternion,
}

crate::impl_dds_type!(
    Pose, NativePose, "geometry_msgs::msg::dds_::Pose_", POSE_INFO, POSE_MAP, {
        position: crate::protocol::idl::ros2::Point,
        orientation: crate::protocol::idl::ros2::Quaternion,
    }
);

const QUATERNION_STAMPED_INFO: &[u8] = include_bytes!("metadata/ros2/QuaternionStamped.info.bin");
const QUATERNION_STAMPED_MAP: &[u8] = include_bytes!("metadata/ros2/QuaternionStamped.map.bin");

/// `geometry_msgs::msg::dds_::QuaternionStamped_`，来源：`include/unitree/idl/ros2/QuaternionStamped_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct QuaternionStamped {
    pub header: crate::protocol::idl::ros2::Header,
    pub quaternion: crate::protocol::idl::ros2::Quaternion,
}

crate::impl_dds_type!(
    QuaternionStamped, NativeQuaternionStamped, "geometry_msgs::msg::dds_::QuaternionStamped_", QUATERNION_STAMPED_INFO, QUATERNION_STAMPED_MAP, {
        header: crate::protocol::idl::ros2::Header,
        quaternion: crate::protocol::idl::ros2::Quaternion,
    }
);

const QUATERNION_INFO: &[u8] = include_bytes!("metadata/ros2/Quaternion.info.bin");
const QUATERNION_MAP: &[u8] = include_bytes!("metadata/ros2/Quaternion.map.bin");

/// `geometry_msgs::msg::dds_::Quaternion_`，来源：`include/unitree/idl/ros2/Quaternion_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Quaternion {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub w: f64,
}

crate::impl_dds_type!(
    Quaternion, NativeQuaternion, "geometry_msgs::msg::dds_::Quaternion_", QUATERNION_INFO, QUATERNION_MAP, {
        x: f64,
        y: f64,
        z: f64,
        w: f64,
    }
);

const STRING_MSG_INFO: &[u8] = include_bytes!("metadata/ros2/StringMsg.info.bin");
const STRING_MSG_MAP: &[u8] = include_bytes!("metadata/ros2/StringMsg.map.bin");

/// `std_msgs::msg::dds_::String_`，来源：`include/unitree/idl/ros2/String_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct StringMsg {
    pub data: String,
}

crate::impl_dds_type!(
    StringMsg, NativeStringMsg, "std_msgs::msg::dds_::String_", STRING_MSG_INFO, STRING_MSG_MAP, {
        data: String,
    }
);

const TIME_INFO: &[u8] = include_bytes!("metadata/ros2/Time.info.bin");
const TIME_MAP: &[u8] = include_bytes!("metadata/ros2/Time.map.bin");

/// `builtin_interfaces::msg::dds_::Time_`，来源：`include/unitree/idl/ros2/Time_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Time {
    pub sec: i32,
    pub nanosec: u32,
}

crate::impl_dds_type!(
    Time, NativeTime, "builtin_interfaces::msg::dds_::Time_", TIME_INFO, TIME_MAP, {
        sec: i32,
        nanosec: u32,
    }
);

const TWIST_STAMPED_INFO: &[u8] = include_bytes!("metadata/ros2/TwistStamped.info.bin");
const TWIST_STAMPED_MAP: &[u8] = include_bytes!("metadata/ros2/TwistStamped.map.bin");

/// `geometry_msgs::msg::dds_::TwistStamped_`，来源：`include/unitree/idl/ros2/TwistStamped_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct TwistStamped {
    pub header: crate::protocol::idl::ros2::Header,
    pub twist: crate::protocol::idl::ros2::Twist,
}

crate::impl_dds_type!(
    TwistStamped, NativeTwistStamped, "geometry_msgs::msg::dds_::TwistStamped_", TWIST_STAMPED_INFO, TWIST_STAMPED_MAP, {
        header: crate::protocol::idl::ros2::Header,
        twist: crate::protocol::idl::ros2::Twist,
    }
);

const TWIST_WITH_COVARIANCE_STAMPED_INFO: &[u8] =
    include_bytes!("metadata/ros2/TwistWithCovarianceStamped.info.bin");
const TWIST_WITH_COVARIANCE_STAMPED_MAP: &[u8] =
    include_bytes!("metadata/ros2/TwistWithCovarianceStamped.map.bin");

/// `geometry_msgs::msg::dds_::TwistWithCovarianceStamped_`，来源：`include/unitree/idl/ros2/TwistWithCovarianceStamped_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct TwistWithCovarianceStamped {
    pub header: crate::protocol::idl::ros2::Header,
    pub twist: crate::protocol::idl::ros2::TwistWithCovariance,
}

crate::impl_dds_type!(
    TwistWithCovarianceStamped, NativeTwistWithCovarianceStamped, "geometry_msgs::msg::dds_::TwistWithCovarianceStamped_", TWIST_WITH_COVARIANCE_STAMPED_INFO, TWIST_WITH_COVARIANCE_STAMPED_MAP, {
        header: crate::protocol::idl::ros2::Header,
        twist: crate::protocol::idl::ros2::TwistWithCovariance,
    }
);

const TWIST_WITH_COVARIANCE_INFO: &[u8] =
    include_bytes!("metadata/ros2/TwistWithCovariance.info.bin");
const TWIST_WITH_COVARIANCE_MAP: &[u8] =
    include_bytes!("metadata/ros2/TwistWithCovariance.map.bin");

/// `geometry_msgs::msg::dds_::TwistWithCovariance_`，来源：`include/unitree/idl/ros2/TwistWithCovariance_.hpp`。
#[derive(Clone, Debug, PartialEq)]
pub struct TwistWithCovariance {
    pub twist: crate::protocol::idl::ros2::Twist,
    pub covariance: [f64; 36],
}

impl Default for TwistWithCovariance {
    fn default() -> Self {
        Self {
            twist: Default::default(),
            covariance: std::array::from_fn(|_| Default::default()),
        }
    }
}

crate::impl_dds_type!(
    TwistWithCovariance, NativeTwistWithCovariance, "geometry_msgs::msg::dds_::TwistWithCovariance_", TWIST_WITH_COVARIANCE_INFO, TWIST_WITH_COVARIANCE_MAP, {
        twist: crate::protocol::idl::ros2::Twist,
        covariance: [f64; 36],
    }
);

const TWIST_INFO: &[u8] = include_bytes!("metadata/ros2/Twist.info.bin");
const TWIST_MAP: &[u8] = include_bytes!("metadata/ros2/Twist.map.bin");

/// `geometry_msgs::msg::dds_::Twist_`，来源：`include/unitree/idl/ros2/Twist_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Twist {
    pub linear: crate::protocol::idl::ros2::Vector3,
    pub angular: crate::protocol::idl::ros2::Vector3,
}

crate::impl_dds_type!(
    Twist, NativeTwist, "geometry_msgs::msg::dds_::Twist_", TWIST_INFO, TWIST_MAP, {
        linear: crate::protocol::idl::ros2::Vector3,
        angular: crate::protocol::idl::ros2::Vector3,
    }
);

const VECTOR3_INFO: &[u8] = include_bytes!("metadata/ros2/Vector3.info.bin");
const VECTOR3_MAP: &[u8] = include_bytes!("metadata/ros2/Vector3.map.bin");

/// `geometry_msgs::msg::dds_::Vector3_`，来源：`include/unitree/idl/ros2/Vector3_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Vector3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

crate::impl_dds_type!(
    Vector3, NativeVector3, "geometry_msgs::msg::dds_::Vector3_", VECTOR3_INFO, VECTOR3_MAP, {
        x: f64,
        y: f64,
        z: f64,
    }
);

#[cfg(test)]
mod tests {
    use super::Header;
    use super::Imu;
    use super::MapMetaData;
    use super::OccupancyGrid;
    use super::Odometry;
    use super::Point;
    use super::Point32;
    use super::PointCloud2;
    use super::PointField;
    use super::PointStamped;
    use super::Pose;
    use super::Pose2d;
    use super::PoseStamped;
    use super::PoseWithCovariance;
    use super::PoseWithCovarianceStamped;
    use super::Quaternion;
    use super::QuaternionStamped;
    use super::StringMsg;
    use super::Time;
    use super::Twist;
    use super::TwistStamped;
    use super::TwistWithCovariance;
    use super::TwistWithCovarianceStamped;
    use super::Vector3;
    use crate::protocol::idl::test_support::Sample;
    use crate::protocol::idl::test_support::check;

    impl Sample for Header {
        fn sample(seed: &mut u64) -> Self {
            Self {
                stamp: Sample::sample(seed),
                frame_id: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn header_cpp_wire_contract() {
        check::<Header>(
            "std_msgs::msg::dds_::Header_",
            include_bytes!("fixtures/ros2/Header.cdr"),
        );
    }

    impl Sample for Imu {
        fn sample(seed: &mut u64) -> Self {
            Self {
                header: Sample::sample(seed),
                orientation: Sample::sample(seed),
                orientation_covariance: Sample::sample(seed),
                angular_velocity: Sample::sample(seed),
                angular_velocity_covariance: Sample::sample(seed),
                linear_acceleration: Sample::sample(seed),
                linear_acceleration_covariance: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn imu_cpp_wire_contract() {
        check::<Imu>(
            "sensor_msgs::msg::dds_::Imu_",
            include_bytes!("fixtures/ros2/Imu.cdr"),
        );
    }

    impl Sample for MapMetaData {
        fn sample(seed: &mut u64) -> Self {
            Self {
                map_load_time: Sample::sample(seed),
                resolution: Sample::sample(seed),
                width: Sample::sample(seed),
                height: Sample::sample(seed),
                origin: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn map_meta_data_cpp_wire_contract() {
        check::<MapMetaData>(
            "nav_msgs::msg::dds_::MapMetaData_",
            include_bytes!("fixtures/ros2/MapMetaData.cdr"),
        );
    }

    impl Sample for OccupancyGrid {
        fn sample(seed: &mut u64) -> Self {
            Self {
                header: Sample::sample(seed),
                info: Sample::sample(seed),
                data: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn occupancy_grid_cpp_wire_contract() {
        check::<OccupancyGrid>(
            "nav_msgs::msg::dds_::OccupancyGrid_",
            include_bytes!("fixtures/ros2/OccupancyGrid.cdr"),
        );
    }

    impl Sample for Odometry {
        fn sample(seed: &mut u64) -> Self {
            Self {
                header: Sample::sample(seed),
                child_frame_id: Sample::sample(seed),
                pose: Sample::sample(seed),
                twist: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn odometry_cpp_wire_contract() {
        check::<Odometry>(
            "nav_msgs::msg::dds_::Odometry_",
            include_bytes!("fixtures/ros2/Odometry.cdr"),
        );
    }

    impl Sample for Point32 {
        fn sample(seed: &mut u64) -> Self {
            Self {
                x: Sample::sample(seed),
                y: Sample::sample(seed),
                z: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn point32_cpp_wire_contract() {
        check::<Point32>(
            "geometry_msgs::msg::dds_::Point32_",
            include_bytes!("fixtures/ros2/Point32.cdr"),
        );
    }

    impl Sample for PointCloud2 {
        fn sample(seed: &mut u64) -> Self {
            Self {
                header: Sample::sample(seed),
                height: Sample::sample(seed),
                width: Sample::sample(seed),
                fields: Sample::sample(seed),
                is_bigendian: Sample::sample(seed),
                point_step: Sample::sample(seed),
                row_step: Sample::sample(seed),
                data: Sample::sample(seed),
                is_dense: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn point_cloud2_cpp_wire_contract() {
        check::<PointCloud2>(
            "sensor_msgs::msg::dds_::PointCloud2_",
            include_bytes!("fixtures/ros2/PointCloud2.cdr"),
        );
    }

    impl Sample for PointField {
        fn sample(seed: &mut u64) -> Self {
            Self {
                name: Sample::sample(seed),
                offset: Sample::sample(seed),
                datatype: Sample::sample(seed),
                count: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn point_field_cpp_wire_contract() {
        check::<PointField>(
            "sensor_msgs::msg::dds_::PointField_",
            include_bytes!("fixtures/ros2/PointField.cdr"),
        );
    }

    impl Sample for PointStamped {
        fn sample(seed: &mut u64) -> Self {
            Self {
                header: Sample::sample(seed),
                point: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn point_stamped_cpp_wire_contract() {
        check::<PointStamped>(
            "geometry_msgs::msg::dds_::PointStamped_",
            include_bytes!("fixtures/ros2/PointStamped.cdr"),
        );
    }

    impl Sample for Point {
        fn sample(seed: &mut u64) -> Self {
            Self {
                x: Sample::sample(seed),
                y: Sample::sample(seed),
                z: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn point_cpp_wire_contract() {
        check::<Point>(
            "geometry_msgs::msg::dds_::Point_",
            include_bytes!("fixtures/ros2/Point.cdr"),
        );
    }

    impl Sample for Pose2d {
        fn sample(seed: &mut u64) -> Self {
            Self {
                x: Sample::sample(seed),
                y: Sample::sample(seed),
                theta: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn pose2d_cpp_wire_contract() {
        check::<Pose2d>(
            "geometry_msgs::msg::dds_::Pose2D_",
            include_bytes!("fixtures/ros2/Pose2d.cdr"),
        );
    }

    impl Sample for PoseStamped {
        fn sample(seed: &mut u64) -> Self {
            Self {
                header: Sample::sample(seed),
                pose: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn pose_stamped_cpp_wire_contract() {
        check::<PoseStamped>(
            "geometry_msgs::msg::dds_::PoseStamped_",
            include_bytes!("fixtures/ros2/PoseStamped.cdr"),
        );
    }

    impl Sample for PoseWithCovarianceStamped {
        fn sample(seed: &mut u64) -> Self {
            Self {
                header: Sample::sample(seed),
                pose: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn pose_with_covariance_stamped_cpp_wire_contract() {
        check::<PoseWithCovarianceStamped>(
            "geometry_msgs::msg::dds_::PoseWithCovarianceStamped_",
            include_bytes!("fixtures/ros2/PoseWithCovarianceStamped.cdr"),
        );
    }

    impl Sample for PoseWithCovariance {
        fn sample(seed: &mut u64) -> Self {
            Self {
                pose: Sample::sample(seed),
                covariance: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn pose_with_covariance_cpp_wire_contract() {
        check::<PoseWithCovariance>(
            "geometry_msgs::msg::dds_::PoseWithCovariance_",
            include_bytes!("fixtures/ros2/PoseWithCovariance.cdr"),
        );
    }

    impl Sample for Pose {
        fn sample(seed: &mut u64) -> Self {
            Self {
                position: Sample::sample(seed),
                orientation: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn pose_cpp_wire_contract() {
        check::<Pose>(
            "geometry_msgs::msg::dds_::Pose_",
            include_bytes!("fixtures/ros2/Pose.cdr"),
        );
    }

    impl Sample for QuaternionStamped {
        fn sample(seed: &mut u64) -> Self {
            Self {
                header: Sample::sample(seed),
                quaternion: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn quaternion_stamped_cpp_wire_contract() {
        check::<QuaternionStamped>(
            "geometry_msgs::msg::dds_::QuaternionStamped_",
            include_bytes!("fixtures/ros2/QuaternionStamped.cdr"),
        );
    }

    impl Sample for Quaternion {
        fn sample(seed: &mut u64) -> Self {
            Self {
                x: Sample::sample(seed),
                y: Sample::sample(seed),
                z: Sample::sample(seed),
                w: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn quaternion_cpp_wire_contract() {
        check::<Quaternion>(
            "geometry_msgs::msg::dds_::Quaternion_",
            include_bytes!("fixtures/ros2/Quaternion.cdr"),
        );
    }

    impl Sample for StringMsg {
        fn sample(seed: &mut u64) -> Self {
            Self {
                data: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn string_msg_cpp_wire_contract() {
        check::<StringMsg>(
            "std_msgs::msg::dds_::String_",
            include_bytes!("fixtures/ros2/StringMsg.cdr"),
        );
    }

    impl Sample for Time {
        fn sample(seed: &mut u64) -> Self {
            Self {
                sec: Sample::sample(seed),
                nanosec: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn time_cpp_wire_contract() {
        check::<Time>(
            "builtin_interfaces::msg::dds_::Time_",
            include_bytes!("fixtures/ros2/Time.cdr"),
        );
    }

    impl Sample for TwistStamped {
        fn sample(seed: &mut u64) -> Self {
            Self {
                header: Sample::sample(seed),
                twist: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn twist_stamped_cpp_wire_contract() {
        check::<TwistStamped>(
            "geometry_msgs::msg::dds_::TwistStamped_",
            include_bytes!("fixtures/ros2/TwistStamped.cdr"),
        );
    }

    impl Sample for TwistWithCovarianceStamped {
        fn sample(seed: &mut u64) -> Self {
            Self {
                header: Sample::sample(seed),
                twist: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn twist_with_covariance_stamped_cpp_wire_contract() {
        check::<TwistWithCovarianceStamped>(
            "geometry_msgs::msg::dds_::TwistWithCovarianceStamped_",
            include_bytes!("fixtures/ros2/TwistWithCovarianceStamped.cdr"),
        );
    }

    impl Sample for TwistWithCovariance {
        fn sample(seed: &mut u64) -> Self {
            Self {
                twist: Sample::sample(seed),
                covariance: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn twist_with_covariance_cpp_wire_contract() {
        check::<TwistWithCovariance>(
            "geometry_msgs::msg::dds_::TwistWithCovariance_",
            include_bytes!("fixtures/ros2/TwistWithCovariance.cdr"),
        );
    }

    impl Sample for Twist {
        fn sample(seed: &mut u64) -> Self {
            Self {
                linear: Sample::sample(seed),
                angular: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn twist_cpp_wire_contract() {
        check::<Twist>(
            "geometry_msgs::msg::dds_::Twist_",
            include_bytes!("fixtures/ros2/Twist.cdr"),
        );
    }

    impl Sample for Vector3 {
        fn sample(seed: &mut u64) -> Self {
            Self {
                x: Sample::sample(seed),
                y: Sample::sample(seed),
                z: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn vector3_cpp_wire_contract() {
        check::<Vector3>(
            "geometry_msgs::msg::dds_::Vector3_",
            include_bytes!("fixtures/ros2/Vector3.cdr"),
        );
    }

    #[tokio::test]
    async fn cpp_metadata_creates_native_topics() {
        let factory =
            crate::transport::test_support::factory(225, crate::transport::ChannelQos::default())
                .await;
        crate::protocol::idl::test_support::native_roundtrip::<Header>(
            &factory,
            "sdk2_schema_ros2_Header",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<Imu>(
            &factory,
            "sdk2_schema_ros2_Imu",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<MapMetaData>(
            &factory,
            "sdk2_schema_ros2_MapMetaData",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<OccupancyGrid>(
            &factory,
            "sdk2_schema_ros2_OccupancyGrid",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<Odometry>(
            &factory,
            "sdk2_schema_ros2_Odometry",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<Point32>(
            &factory,
            "sdk2_schema_ros2_Point32",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<PointCloud2>(
            &factory,
            "sdk2_schema_ros2_PointCloud2",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<PointField>(
            &factory,
            "sdk2_schema_ros2_PointField",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<PointStamped>(
            &factory,
            "sdk2_schema_ros2_PointStamped",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<Point>(
            &factory,
            "sdk2_schema_ros2_Point",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<Pose2d>(
            &factory,
            "sdk2_schema_ros2_Pose2d",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<PoseStamped>(
            &factory,
            "sdk2_schema_ros2_PoseStamped",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<PoseWithCovarianceStamped>(
            &factory,
            "sdk2_schema_ros2_PoseWithCovarianceStamped",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<PoseWithCovariance>(
            &factory,
            "sdk2_schema_ros2_PoseWithCovariance",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<Pose>(
            &factory,
            "sdk2_schema_ros2_Pose",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<QuaternionStamped>(
            &factory,
            "sdk2_schema_ros2_QuaternionStamped",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<Quaternion>(
            &factory,
            "sdk2_schema_ros2_Quaternion",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<StringMsg>(
            &factory,
            "sdk2_schema_ros2_StringMsg",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<Time>(
            &factory,
            "sdk2_schema_ros2_Time",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<TwistStamped>(
            &factory,
            "sdk2_schema_ros2_TwistStamped",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<TwistWithCovarianceStamped>(
            &factory,
            "sdk2_schema_ros2_TwistWithCovarianceStamped",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<TwistWithCovariance>(
            &factory,
            "sdk2_schema_ros2_TwistWithCovariance",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<Twist>(
            &factory,
            "sdk2_schema_ros2_Twist",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<Vector3>(
            &factory,
            "sdk2_schema_ros2_Vector3",
        )
        .await;
        factory.close().await.unwrap();
    }
}
