//! 显式指定大小的手部消息，补充 C++ 的全零或空默认值。
use super::hg::HandCmd;
use super::hg::HandState;
use super::hg::MotorCmd;
use super::hg::MotorState;
use super::hg::PressSensorState;

impl HandCmd {
    /// 创建全零的手部指令，并指定电机数量。
    ///
    /// `with_motor_count(7)` 复现 Python `idl/default.py` 的手部指令。
    /// [`Default`] 遵循 C++ 行为，将变长序列保留为空。
    pub fn with_motor_count(motor_count: usize) -> Self {
        Self {
            motor_cmd: vec![MotorCmd::default(); motor_count],
            ..Self::default()
        }
    }
}

impl HandState {
    /// 创建全零的手部状态，并显式指定各组件序列的大小。
    ///
    /// Python `idl/default.py` 使用 `(7, 7)`，C++ Dex3 示例使用 `(7, 9)`；
    /// 这两种选择不同，因此 [`Default`] 均不默认采用。
    pub fn with_counts(motor_count: usize, pressure_sensor_count: usize) -> Self {
        Self {
            motor_state: vec![MotorState::default(); motor_count],
            press_sensor_state: vec![PressSensorState::default(); pressure_sensor_count],
            ..Self::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::HandCmd;
    use super::HandState;

    #[test]
    fn hand_factory_shapes_preserve_python_without_changing_cpp_defaults() {
        assert!(HandCmd::default().motor_cmd.is_empty());
        assert!(HandState::default().motor_state.is_empty());
        assert!(HandState::default().press_sensor_state.is_empty());
        let mut python_command = HandCmd::with_motor_count(7);
        let python_state = HandState::with_counts(7, 7);
        assert_eq!(python_command.motor_cmd.len(), 7);
        assert_eq!(python_state.motor_state.len(), 7);
        assert_eq!(python_state.press_sensor_state.len(), 7);
        // 每个初始化的电机都独立拥有其数据，类似 Python 的列表推导式，
        // 而非重复引用同一个对象。
        python_command.motor_cmd[0].q = 1.0;
        assert_eq!(python_command.motor_cmd[1].q, 0.0);
        let cpp_dex3_state = HandState::with_counts(7, 9);
        assert_eq!(cpp_dex3_state.press_sensor_state.len(), 9);
    }
}
