//! C++ G1 和 H2 SDK 共用的运行时终止条件。
//!
//! 阈值采用严格比较。四元数分量按 `[w, x, y, z]` 顺序解释且不归一化，
//! 与 SDK 中 Eigen 的行为一致。

use crate::protocol::idl::hg::BmsState;
use crate::protocol::idl::hg::LowState;
use crate::transport::ChannelSubscriber;
use std::time::Duration;
use std::time::Instant;

pub const DEFAULT_ORIENTATION_LIMIT: f32 = 1.0;
pub const DEFAULT_JOINT_VELOCITY_LIMIT: f32 = 10.0;
pub const DEFAULT_ANGULAR_VELOCITY_LIMIT: f32 = 6.0;
pub const DEFAULT_WINDING_TEMPERATURE_LIMIT: f32 = 120.0;
pub const DEFAULT_CASING_TEMPERATURE_LIMIT: f32 = 85.0;
pub const DEFAULT_BATTERY_SOC_LIMIT: f32 = 20.0;
pub const DEFAULT_CONNECTION_TIMEOUT: Duration = Duration::from_secs(1);

pub fn bad_orientation(state: &LowState, limit_angle: f32) -> bool {
    let [w, x, y, z] = state.imu_state.quaternion;
    let vector = [-x, -y, -z];
    let gravity = [0.0, 0.0, -1.0];
    // 保留 Eigen 的叉积步骤，而非简化为仅计算 x/y：
    // 即使 w 或 z 乘以零，也必须传播其 NaN/Inf 值。
    let mut uv = [
        vector[1] * gravity[2] - vector[2] * gravity[1],
        vector[2] * gravity[0] - vector[0] * gravity[2],
        vector[0] * gravity[1] - vector[1] * gravity[0],
    ];
    for component in &mut uv {
        *component += *component;
    }
    let projected_gravity_z = (gravity[2] + w * uv[2]) + (vector[0] * uv[1] - vector[1] * uv[0]);
    (-projected_gravity_z).acos().abs() > limit_angle
}

pub fn joint_vel_out_of_limit(state: &LowState, limit_velocity: f32) -> bool {
    state
        .motor_state
        .iter()
        .any(|motor| motor.dq.abs() > limit_velocity)
}

pub fn ang_vel_out_of_limit(state: &LowState, limit_velocity: f32) -> bool {
    state
        .imu_state
        .gyroscope
        .iter()
        .any(|velocity| velocity.abs() > limit_velocity)
}

pub fn motor_winding_overheat(state: &LowState, limit_temperature: f32) -> bool {
    state
        .motor_state
        .iter()
        .any(|motor| f32::from(motor.temperature[1]) > limit_temperature)
}

pub fn motor_casing_overheat(state: &LowState, limit_temperature: f32) -> bool {
    state
        .motor_state
        .iter()
        .any(|motor| f32::from(motor.temperature[0]) > limit_temperature)
}

pub fn low_battery(state: &BmsState, limit_soc: f32) -> bool {
    f32::from(state.soc) < limit_soc
}

pub fn lost_connection(subscriber: &ChannelSubscriber<LowState>, timeout: Duration) -> bool {
    super::expired(
        subscriber.last_data_available_time(),
        Instant::now(),
        timeout,
    )
}

#[cfg(test)]
mod tests {
    use super::DEFAULT_ORIENTATION_LIMIT;
    use super::ang_vel_out_of_limit;
    use super::bad_orientation;
    use super::joint_vel_out_of_limit;
    use super::low_battery;
    use super::motor_casing_overheat;
    use super::motor_winding_overheat;
    use crate::protocol::idl::hg::BmsState;
    use crate::protocol::idl::hg::LowState;

    #[test]
    fn orientation_uses_wxyz_and_cpp_nan_behavior() {
        let mut state = LowState::default();
        state.imu_state.quaternion = [1.0, 0.0, 0.0, 0.0];
        assert!(!bad_orientation(&state, DEFAULT_ORIENTATION_LIMIT));
        state.imu_state.quaternion = [0.0, 1.0, 0.0, 0.0];
        assert!(bad_orientation(&state, DEFAULT_ORIENTATION_LIMIT));
        state.imu_state.quaternion = [0.0, 0.0, 0.0, 1.0];
        assert!(!bad_orientation(&state, DEFAULT_ORIENTATION_LIMIT));
        state.imu_state.quaternion = [0.0, 2.0, 0.0, 0.0];
        assert!(!bad_orientation(&state, DEFAULT_ORIENTATION_LIMIT));
        for component in 0..4 {
            for nonfinite in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
                state.imu_state.quaternion = [0.0, 1.0, 0.0, 0.0];
                state.imu_state.quaternion[component] = nonfinite;
                assert!(!bad_orientation(&state, DEFAULT_ORIENTATION_LIMIT));
            }
        }
    }

    #[test]
    fn limits_are_strict_cover_all_motors_and_use_correct_temperature_slot() {
        let mut state = LowState::default();
        state.motor_state[34].dq = -10.0;
        assert!(!joint_vel_out_of_limit(&state, 10.0));
        state.motor_state[34].dq = -10.001;
        assert!(joint_vel_out_of_limit(&state, 10.0));
        state.imu_state.gyroscope[2] = -6.0;
        assert!(!ang_vel_out_of_limit(&state, 6.0));
        state.imu_state.gyroscope[2] = -6.001;
        assert!(ang_vel_out_of_limit(&state, 6.0));
        state.motor_state[34].temperature = [85, 120];
        assert!(!motor_winding_overheat(&state, 120.0));
        assert!(!motor_casing_overheat(&state, 85.0));
        state.motor_state[34].temperature[1] = 121;
        assert!(motor_winding_overheat(&state, 120.0));
        assert!(!motor_casing_overheat(&state, 85.0));
        state.motor_state[34].temperature[0] = 86;
        assert!(motor_casing_overheat(&state, 85.0));
        let mut bms = BmsState {
            soc: 20,
            ..BmsState::default()
        };
        assert!(!low_battery(&bms, 20.0));
        bms.soc = 19;
        assert!(low_battery(&bms, 20.0));
    }
}
