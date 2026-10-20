//! DDS message declarations matching the upstream C++ IDL.
//! Regenerate with `python3 scripts/generate_idl.py --cpp ../unitree_sdk2`.

const HEADER_INFO: &[u8] = include_bytes!("metadata/ros2/Header.info.bin");
const HEADER_MAP: &[u8] = include_bytes!("metadata/ros2/Header.map.bin");

/// `std_msgs::msg::dds_::Header_` from `include/unitree/idl/ros2/Header_.hpp`.
#[derive(Clone, Debug, PartialEq, Default, cyclonedds::DdsTypeDerive)]
#[dds_typename("std_msgs::msg::dds_::Header_")]
#[dds_type_metadata(info = "HEADER_INFO", map = "HEADER_MAP")]
pub struct Header {
    pub stamp: crate::idl::ros2::Time,
    pub frame_id: String,
}

const IMU_INFO: &[u8] = include_bytes!("metadata/ros2/Imu.info.bin");
const IMU_MAP: &[u8] = include_bytes!("metadata/ros2/Imu.map.bin");

/// `sensor_msgs::msg::dds_::Imu_` from `include/unitree/idl/ros2/Imu_.hpp`.
#[derive(Clone, Debug, PartialEq, Default, cyclonedds::DdsTypeDerive)]
#[dds_typename("sensor_msgs::msg::dds_::Imu_")]
#[dds_type_metadata(info = "IMU_INFO", map = "IMU_MAP")]
pub struct Imu {
    pub header: crate::idl::ros2::Header,
    pub orientation: crate::idl::ros2::Quaternion,
    pub orientation_covariance: [f64; 9],
    pub angular_velocity: crate::idl::ros2::Vector3,
    pub angular_velocity_covariance: [f64; 9],
    pub linear_acceleration: crate::idl::ros2::Vector3,
    pub linear_acceleration_covariance: [f64; 9],
}

const MAP_META_DATA_INFO: &[u8] = include_bytes!("metadata/ros2/MapMetaData.info.bin");
const MAP_META_DATA_MAP: &[u8] = include_bytes!("metadata/ros2/MapMetaData.map.bin");

/// `nav_msgs::msg::dds_::MapMetaData_` from `include/unitree/idl/ros2/MapMetaData_.hpp`.
#[derive(Clone, Debug, PartialEq, Default, cyclonedds::DdsTypeDerive)]
#[dds_typename("nav_msgs::msg::dds_::MapMetaData_")]
#[dds_type_metadata(info = "MAP_META_DATA_INFO", map = "MAP_META_DATA_MAP")]
pub struct MapMetaData {
    pub map_load_time: crate::idl::ros2::Time,
    pub resolution: f32,
    pub width: u32,
    pub height: u32,
    pub origin: crate::idl::ros2::Pose,
}

const OCCUPANCY_GRID_INFO: &[u8] = include_bytes!("metadata/ros2/OccupancyGrid.info.bin");
const OCCUPANCY_GRID_MAP: &[u8] = include_bytes!("metadata/ros2/OccupancyGrid.map.bin");

/// `nav_msgs::msg::dds_::OccupancyGrid_` from `include/unitree/idl/ros2/OccupancyGrid_.hpp`.
#[derive(Clone, Debug, PartialEq, Default, cyclonedds::DdsTypeDerive)]
#[dds_typename("nav_msgs::msg::dds_::OccupancyGrid_")]
#[dds_type_metadata(info = "OCCUPANCY_GRID_INFO", map = "OCCUPANCY_GRID_MAP")]
pub struct OccupancyGrid {
    pub header: crate::idl::ros2::Header,
    pub info: crate::idl::ros2::MapMetaData,
    pub data: Vec<u8>,
}

const ODOMETRY_INFO: &[u8] = include_bytes!("metadata/ros2/Odometry.info.bin");
const ODOMETRY_MAP: &[u8] = include_bytes!("metadata/ros2/Odometry.map.bin");

/// `nav_msgs::msg::dds_::Odometry_` from `include/unitree/idl/ros2/Odometry_.hpp`.
#[derive(Clone, Debug, PartialEq, Default, cyclonedds::DdsTypeDerive)]
#[dds_typename("nav_msgs::msg::dds_::Odometry_")]
#[dds_type_metadata(info = "ODOMETRY_INFO", map = "ODOMETRY_MAP")]
pub struct Odometry {
    pub header: crate::idl::ros2::Header,
    pub child_frame_id: String,
    pub pose: crate::idl::ros2::PoseWithCovariance,
    pub twist: crate::idl::ros2::TwistWithCovariance,
}

const POINT32_INFO: &[u8] = include_bytes!("metadata/ros2/Point32.info.bin");
const POINT32_MAP: &[u8] = include_bytes!("metadata/ros2/Point32.map.bin");

/// `geometry_msgs::msg::dds_::Point32_` from `include/unitree/idl/ros2/Point32_.hpp`.
#[derive(Clone, Debug, PartialEq, Default, cyclonedds::DdsTypeDerive)]
#[dds_typename("geometry_msgs::msg::dds_::Point32_")]
#[dds_type_metadata(info = "POINT32_INFO", map = "POINT32_MAP")]
pub struct Point32 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

const POINT_CLOUD2_INFO: &[u8] = include_bytes!("metadata/ros2/PointCloud2.info.bin");
const POINT_CLOUD2_MAP: &[u8] = include_bytes!("metadata/ros2/PointCloud2.map.bin");

/// `sensor_msgs::msg::dds_::PointCloud2_` from `include/unitree/idl/ros2/PointCloud2_.hpp`.
#[derive(Clone, Debug, PartialEq, Default, cyclonedds::DdsTypeDerive)]
#[dds_typename("sensor_msgs::msg::dds_::PointCloud2_")]
#[dds_type_metadata(info = "POINT_CLOUD2_INFO", map = "POINT_CLOUD2_MAP")]
pub struct PointCloud2 {
    pub header: crate::idl::ros2::Header,
    pub height: u32,
    pub width: u32,
    pub fields: Vec<crate::idl::ros2::PointField>,
    pub is_bigendian: bool,
    pub point_step: u32,
    pub row_step: u32,
    pub data: Vec<u8>,
    pub is_dense: bool,
}

const POINT_FIELD_INFO: &[u8] = include_bytes!("metadata/ros2/PointField.info.bin");
const POINT_FIELD_MAP: &[u8] = include_bytes!("metadata/ros2/PointField.map.bin");

/// `sensor_msgs::msg::dds_::PointField_` from `include/unitree/idl/ros2/PointField_.hpp`.
#[derive(Clone, Debug, PartialEq, Default, cyclonedds::DdsTypeDerive)]
#[dds_typename("sensor_msgs::msg::dds_::PointField_")]
#[dds_type_metadata(info = "POINT_FIELD_INFO", map = "POINT_FIELD_MAP")]
pub struct PointField {
    pub name: String,
    pub offset: u32,
    pub datatype: u8,
    pub count: u32,
}

const POINT_STAMPED_INFO: &[u8] = include_bytes!("metadata/ros2/PointStamped.info.bin");
const POINT_STAMPED_MAP: &[u8] = include_bytes!("metadata/ros2/PointStamped.map.bin");

/// `geometry_msgs::msg::dds_::PointStamped_` from `include/unitree/idl/ros2/PointStamped_.hpp`.
#[derive(Clone, Debug, PartialEq, Default, cyclonedds::DdsTypeDerive)]
#[dds_typename("geometry_msgs::msg::dds_::PointStamped_")]
#[dds_type_metadata(info = "POINT_STAMPED_INFO", map = "POINT_STAMPED_MAP")]
pub struct PointStamped {
    pub header: crate::idl::ros2::Header,
    pub point: crate::idl::ros2::Point,
}

const POINT_INFO: &[u8] = include_bytes!("metadata/ros2/Point.info.bin");
const POINT_MAP: &[u8] = include_bytes!("metadata/ros2/Point.map.bin");

/// `geometry_msgs::msg::dds_::Point_` from `include/unitree/idl/ros2/Point_.hpp`.
#[derive(Clone, Debug, PartialEq, Default, cyclonedds::DdsTypeDerive)]
#[dds_typename("geometry_msgs::msg::dds_::Point_")]
#[dds_type_metadata(info = "POINT_INFO", map = "POINT_MAP")]
pub struct Point {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

const POSE2D_INFO: &[u8] = include_bytes!("metadata/ros2/Pose2d.info.bin");
const POSE2D_MAP: &[u8] = include_bytes!("metadata/ros2/Pose2d.map.bin");

/// `geometry_msgs::msg::dds_::Pose2D_` from `include/unitree/idl/ros2/Pose2D_.hpp`.
#[derive(Clone, Debug, PartialEq, Default, cyclonedds::DdsTypeDerive)]
#[dds_typename("geometry_msgs::msg::dds_::Pose2D_")]
#[dds_type_metadata(info = "POSE2D_INFO", map = "POSE2D_MAP")]
pub struct Pose2d {
    pub x: f64,
    pub y: f64,
    pub theta: f64,
}

const POSE_STAMPED_INFO: &[u8] = include_bytes!("metadata/ros2/PoseStamped.info.bin");
const POSE_STAMPED_MAP: &[u8] = include_bytes!("metadata/ros2/PoseStamped.map.bin");

/// `geometry_msgs::msg::dds_::PoseStamped_` from `include/unitree/idl/ros2/PoseStamped_.hpp`.
#[derive(Clone, Debug, PartialEq, Default, cyclonedds::DdsTypeDerive)]
#[dds_typename("geometry_msgs::msg::dds_::PoseStamped_")]
#[dds_type_metadata(info = "POSE_STAMPED_INFO", map = "POSE_STAMPED_MAP")]
pub struct PoseStamped {
    pub header: crate::idl::ros2::Header,
    pub pose: crate::idl::ros2::Pose,
}

const POSE_WITH_COVARIANCE_STAMPED_INFO: &[u8] =
    include_bytes!("metadata/ros2/PoseWithCovarianceStamped.info.bin");
const POSE_WITH_COVARIANCE_STAMPED_MAP: &[u8] =
    include_bytes!("metadata/ros2/PoseWithCovarianceStamped.map.bin");

/// `geometry_msgs::msg::dds_::PoseWithCovarianceStamped_` from `include/unitree/idl/ros2/PoseWithCovarianceStamped_.hpp`.
#[derive(Clone, Debug, PartialEq, Default, cyclonedds::DdsTypeDerive)]
#[dds_typename("geometry_msgs::msg::dds_::PoseWithCovarianceStamped_")]
#[dds_type_metadata(
    info = "POSE_WITH_COVARIANCE_STAMPED_INFO",
    map = "POSE_WITH_COVARIANCE_STAMPED_MAP"
)]
pub struct PoseWithCovarianceStamped {
    pub header: crate::idl::ros2::Header,
    pub pose: crate::idl::ros2::PoseWithCovariance,
}

const POSE_WITH_COVARIANCE_INFO: &[u8] =
    include_bytes!("metadata/ros2/PoseWithCovariance.info.bin");
const POSE_WITH_COVARIANCE_MAP: &[u8] = include_bytes!("metadata/ros2/PoseWithCovariance.map.bin");

/// `geometry_msgs::msg::dds_::PoseWithCovariance_` from `include/unitree/idl/ros2/PoseWithCovariance_.hpp`.
#[derive(Clone, Debug, PartialEq, cyclonedds::DdsTypeDerive)]
#[dds_typename("geometry_msgs::msg::dds_::PoseWithCovariance_")]
#[dds_type_metadata(info = "POSE_WITH_COVARIANCE_INFO", map = "POSE_WITH_COVARIANCE_MAP")]
pub struct PoseWithCovariance {
    pub pose: crate::idl::ros2::Pose,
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

const POSE_INFO: &[u8] = include_bytes!("metadata/ros2/Pose.info.bin");
const POSE_MAP: &[u8] = include_bytes!("metadata/ros2/Pose.map.bin");

/// `geometry_msgs::msg::dds_::Pose_` from `include/unitree/idl/ros2/Pose_.hpp`.
#[derive(Clone, Debug, PartialEq, Default, cyclonedds::DdsTypeDerive)]
#[dds_typename("geometry_msgs::msg::dds_::Pose_")]
#[dds_type_metadata(info = "POSE_INFO", map = "POSE_MAP")]
pub struct Pose {
    pub position: crate::idl::ros2::Point,
    pub orientation: crate::idl::ros2::Quaternion,
}

const QUATERNION_STAMPED_INFO: &[u8] = include_bytes!("metadata/ros2/QuaternionStamped.info.bin");
const QUATERNION_STAMPED_MAP: &[u8] = include_bytes!("metadata/ros2/QuaternionStamped.map.bin");

/// `geometry_msgs::msg::dds_::QuaternionStamped_` from `include/unitree/idl/ros2/QuaternionStamped_.hpp`.
#[derive(Clone, Debug, PartialEq, Default, cyclonedds::DdsTypeDerive)]
#[dds_typename("geometry_msgs::msg::dds_::QuaternionStamped_")]
#[dds_type_metadata(info = "QUATERNION_STAMPED_INFO", map = "QUATERNION_STAMPED_MAP")]
pub struct QuaternionStamped {
    pub header: crate::idl::ros2::Header,
    pub quaternion: crate::idl::ros2::Quaternion,
}

const QUATERNION_INFO: &[u8] = include_bytes!("metadata/ros2/Quaternion.info.bin");
const QUATERNION_MAP: &[u8] = include_bytes!("metadata/ros2/Quaternion.map.bin");

/// `geometry_msgs::msg::dds_::Quaternion_` from `include/unitree/idl/ros2/Quaternion_.hpp`.
#[derive(Clone, Debug, PartialEq, Default, cyclonedds::DdsTypeDerive)]
#[dds_typename("geometry_msgs::msg::dds_::Quaternion_")]
#[dds_type_metadata(info = "QUATERNION_INFO", map = "QUATERNION_MAP")]
pub struct Quaternion {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub w: f64,
}

const STRING_MSG_INFO: &[u8] = include_bytes!("metadata/ros2/StringMsg.info.bin");
const STRING_MSG_MAP: &[u8] = include_bytes!("metadata/ros2/StringMsg.map.bin");

/// `std_msgs::msg::dds_::String_` from `include/unitree/idl/ros2/String_.hpp`.
#[derive(Clone, Debug, PartialEq, Default, cyclonedds::DdsTypeDerive)]
#[dds_typename("std_msgs::msg::dds_::String_")]
#[dds_type_metadata(info = "STRING_MSG_INFO", map = "STRING_MSG_MAP")]
pub struct StringMsg {
    pub data: String,
}

const TIME_INFO: &[u8] = include_bytes!("metadata/ros2/Time.info.bin");
const TIME_MAP: &[u8] = include_bytes!("metadata/ros2/Time.map.bin");

/// `builtin_interfaces::msg::dds_::Time_` from `include/unitree/idl/ros2/Time_.hpp`.
#[derive(Clone, Debug, PartialEq, Default, cyclonedds::DdsTypeDerive)]
#[dds_typename("builtin_interfaces::msg::dds_::Time_")]
#[dds_type_metadata(info = "TIME_INFO", map = "TIME_MAP")]
pub struct Time {
    pub sec: i32,
    pub nanosec: u32,
}

const TWIST_STAMPED_INFO: &[u8] = include_bytes!("metadata/ros2/TwistStamped.info.bin");
const TWIST_STAMPED_MAP: &[u8] = include_bytes!("metadata/ros2/TwistStamped.map.bin");

/// `geometry_msgs::msg::dds_::TwistStamped_` from `include/unitree/idl/ros2/TwistStamped_.hpp`.
#[derive(Clone, Debug, PartialEq, Default, cyclonedds::DdsTypeDerive)]
#[dds_typename("geometry_msgs::msg::dds_::TwistStamped_")]
#[dds_type_metadata(info = "TWIST_STAMPED_INFO", map = "TWIST_STAMPED_MAP")]
pub struct TwistStamped {
    pub header: crate::idl::ros2::Header,
    pub twist: crate::idl::ros2::Twist,
}

const TWIST_WITH_COVARIANCE_STAMPED_INFO: &[u8] =
    include_bytes!("metadata/ros2/TwistWithCovarianceStamped.info.bin");
const TWIST_WITH_COVARIANCE_STAMPED_MAP: &[u8] =
    include_bytes!("metadata/ros2/TwistWithCovarianceStamped.map.bin");

/// `geometry_msgs::msg::dds_::TwistWithCovarianceStamped_` from `include/unitree/idl/ros2/TwistWithCovarianceStamped_.hpp`.
#[derive(Clone, Debug, PartialEq, Default, cyclonedds::DdsTypeDerive)]
#[dds_typename("geometry_msgs::msg::dds_::TwistWithCovarianceStamped_")]
#[dds_type_metadata(
    info = "TWIST_WITH_COVARIANCE_STAMPED_INFO",
    map = "TWIST_WITH_COVARIANCE_STAMPED_MAP"
)]
pub struct TwistWithCovarianceStamped {
    pub header: crate::idl::ros2::Header,
    pub twist: crate::idl::ros2::TwistWithCovariance,
}

const TWIST_WITH_COVARIANCE_INFO: &[u8] =
    include_bytes!("metadata/ros2/TwistWithCovariance.info.bin");
const TWIST_WITH_COVARIANCE_MAP: &[u8] =
    include_bytes!("metadata/ros2/TwistWithCovariance.map.bin");

/// `geometry_msgs::msg::dds_::TwistWithCovariance_` from `include/unitree/idl/ros2/TwistWithCovariance_.hpp`.
#[derive(Clone, Debug, PartialEq, cyclonedds::DdsTypeDerive)]
#[dds_typename("geometry_msgs::msg::dds_::TwistWithCovariance_")]
#[dds_type_metadata(info = "TWIST_WITH_COVARIANCE_INFO", map = "TWIST_WITH_COVARIANCE_MAP")]
pub struct TwistWithCovariance {
    pub twist: crate::idl::ros2::Twist,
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

const TWIST_INFO: &[u8] = include_bytes!("metadata/ros2/Twist.info.bin");
const TWIST_MAP: &[u8] = include_bytes!("metadata/ros2/Twist.map.bin");

/// `geometry_msgs::msg::dds_::Twist_` from `include/unitree/idl/ros2/Twist_.hpp`.
#[derive(Clone, Debug, PartialEq, Default, cyclonedds::DdsTypeDerive)]
#[dds_typename("geometry_msgs::msg::dds_::Twist_")]
#[dds_type_metadata(info = "TWIST_INFO", map = "TWIST_MAP")]
pub struct Twist {
    pub linear: crate::idl::ros2::Vector3,
    pub angular: crate::idl::ros2::Vector3,
}

const VECTOR3_INFO: &[u8] = include_bytes!("metadata/ros2/Vector3.info.bin");
const VECTOR3_MAP: &[u8] = include_bytes!("metadata/ros2/Vector3.map.bin");

/// `geometry_msgs::msg::dds_::Vector3_` from `include/unitree/idl/ros2/Vector3_.hpp`.
#[derive(Clone, Debug, PartialEq, Default, cyclonedds::DdsTypeDerive)]
#[dds_typename("geometry_msgs::msg::dds_::Vector3_")]
#[dds_type_metadata(info = "VECTOR3_INFO", map = "VECTOR3_MAP")]
pub struct Vector3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::idl::test_support::{Sample, check};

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
            crate::channel::test_support::factory(225, crate::channel::ChannelQos::default()).await;
        factory
            .publisher::<Header>("sdk2_schema_ros2_Header")
            .await
            .unwrap()
            .close()
            .await
            .unwrap();
        factory
            .publisher::<Imu>("sdk2_schema_ros2_Imu")
            .await
            .unwrap()
            .close()
            .await
            .unwrap();
        factory
            .publisher::<MapMetaData>("sdk2_schema_ros2_MapMetaData")
            .await
            .unwrap()
            .close()
            .await
            .unwrap();
        factory
            .publisher::<OccupancyGrid>("sdk2_schema_ros2_OccupancyGrid")
            .await
            .unwrap()
            .close()
            .await
            .unwrap();
        factory
            .publisher::<Odometry>("sdk2_schema_ros2_Odometry")
            .await
            .unwrap()
            .close()
            .await
            .unwrap();
        factory
            .publisher::<Point32>("sdk2_schema_ros2_Point32")
            .await
            .unwrap()
            .close()
            .await
            .unwrap();
        factory
            .publisher::<PointCloud2>("sdk2_schema_ros2_PointCloud2")
            .await
            .unwrap()
            .close()
            .await
            .unwrap();
        factory
            .publisher::<PointField>("sdk2_schema_ros2_PointField")
            .await
            .unwrap()
            .close()
            .await
            .unwrap();
        factory
            .publisher::<PointStamped>("sdk2_schema_ros2_PointStamped")
            .await
            .unwrap()
            .close()
            .await
            .unwrap();
        factory
            .publisher::<Point>("sdk2_schema_ros2_Point")
            .await
            .unwrap()
            .close()
            .await
            .unwrap();
        factory
            .publisher::<Pose2d>("sdk2_schema_ros2_Pose2d")
            .await
            .unwrap()
            .close()
            .await
            .unwrap();
        factory
            .publisher::<PoseStamped>("sdk2_schema_ros2_PoseStamped")
            .await
            .unwrap()
            .close()
            .await
            .unwrap();
        factory
            .publisher::<PoseWithCovarianceStamped>("sdk2_schema_ros2_PoseWithCovarianceStamped")
            .await
            .unwrap()
            .close()
            .await
            .unwrap();
        factory
            .publisher::<PoseWithCovariance>("sdk2_schema_ros2_PoseWithCovariance")
            .await
            .unwrap()
            .close()
            .await
            .unwrap();
        factory
            .publisher::<Pose>("sdk2_schema_ros2_Pose")
            .await
            .unwrap()
            .close()
            .await
            .unwrap();
        factory
            .publisher::<QuaternionStamped>("sdk2_schema_ros2_QuaternionStamped")
            .await
            .unwrap()
            .close()
            .await
            .unwrap();
        factory
            .publisher::<Quaternion>("sdk2_schema_ros2_Quaternion")
            .await
            .unwrap()
            .close()
            .await
            .unwrap();
        factory
            .publisher::<StringMsg>("sdk2_schema_ros2_StringMsg")
            .await
            .unwrap()
            .close()
            .await
            .unwrap();
        factory
            .publisher::<Time>("sdk2_schema_ros2_Time")
            .await
            .unwrap()
            .close()
            .await
            .unwrap();
        factory
            .publisher::<TwistStamped>("sdk2_schema_ros2_TwistStamped")
            .await
            .unwrap()
            .close()
            .await
            .unwrap();
        factory
            .publisher::<TwistWithCovarianceStamped>("sdk2_schema_ros2_TwistWithCovarianceStamped")
            .await
            .unwrap()
            .close()
            .await
            .unwrap();
        factory
            .publisher::<TwistWithCovariance>("sdk2_schema_ros2_TwistWithCovariance")
            .await
            .unwrap()
            .close()
            .await
            .unwrap();
        factory
            .publisher::<Twist>("sdk2_schema_ros2_Twist")
            .await
            .unwrap()
            .close()
            .await
            .unwrap();
        factory
            .publisher::<Vector3>("sdk2_schema_ros2_Vector3")
            .await
            .unwrap()
            .close()
            .await
            .unwrap();
        factory.close().await.unwrap();
    }
}
