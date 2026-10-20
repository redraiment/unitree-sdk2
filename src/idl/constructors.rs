//! Explicitly sized hand messages, complementing the C++ zero/empty defaults.
use super::hg::{HandCmd, HandState, MotorCmd, MotorState, PressSensorState};

impl HandCmd {
    /// Create a zeroed hand command with the requested number of motors.
    ///
    /// `with_motor_count(7)` reproduces Python `idl/default.py`'s hand command.
    /// [`Default`] follows C++ and leaves the variable-length sequence empty.
    pub fn with_motor_count(motor_count: usize) -> Self {
        Self {
            motor_cmd: vec![MotorCmd::default(); motor_count],
            ..Self::default()
        }
    }
}

impl HandState {
    /// Create a zeroed hand state with explicitly sized component sequences.
    ///
    /// Python `idl/default.py` uses `(7, 7)`. The C++ Dex3 example uses `(7, 9)`;
    /// these are distinct choices, so neither is imposed on [`Default`].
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
    use super::*;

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
        // Every initialized motor is independently owned, like the Python
        // list comprehension rather than a repeated reference to one object.
        python_command.motor_cmd[0].q = 1.0;
        assert_eq!(python_command.motor_cmd[1].q, 0.0);
        let cpp_dex3_state = HandState::with_counts(7, 9);
        assert_eq!(cpp_dex3_state.press_sensor_state.len(), 9);
    }
}
