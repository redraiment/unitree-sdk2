//! G1 指令发布器、手部主题及手臂 SDK 权重编码。
use crate::Result;
use crate::protocol::idl::go2;
use crate::protocol::idl::hg as msg;
use crate::protocol::remote::Joystick;
use crate::robot::low_level::MessagePublisher;
use crate::robot::low_level::StateSubscription;
use crate::transport::ChannelFactory;

pub use crate::robot::low_level::terminations;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum JointIndex {
    LeftHipPitch = 0,
    LeftHipRoll = 1,
    LeftHipYaw = 2,
    LeftKnee = 3,
    LeftAnklePitch = 4,
    LeftAnkleRoll = 5,
    RightHipPitch = 6,
    RightHipRoll = 7,
    RightHipYaw = 8,
    RightKnee = 9,
    RightAnklePitch = 10,
    RightAnkleRoll = 11,
    WaistYaw = 12,
    WaistRoll = 13,
    WaistPitch = 14,
    LeftShoulderPitch = 15,
    LeftShoulderRoll = 16,
    LeftShoulderYaw = 17,
    LeftElbow = 18,
    LeftWristRoll = 19,
    LeftWristPitch = 20,
    LeftWristYaw = 21,
    RightShoulderPitch = 22,
    RightShoulderRoll = 23,
    RightShoulderYaw = 24,
    RightElbow = 25,
    RightWristRoll = 26,
    RightWristPitch = 27,
    RightWristYaw = 28,
}

pub const ARM_JOINTS: [JointIndex; 17] = [
    JointIndex::LeftShoulderPitch,
    JointIndex::LeftShoulderRoll,
    JointIndex::LeftShoulderYaw,
    JointIndex::LeftElbow,
    JointIndex::LeftWristRoll,
    JointIndex::LeftWristPitch,
    JointIndex::LeftWristYaw,
    JointIndex::RightShoulderPitch,
    JointIndex::RightShoulderRoll,
    JointIndex::RightShoulderYaw,
    JointIndex::RightElbow,
    JointIndex::RightWristRoll,
    JointIndex::RightWristPitch,
    JointIndex::RightWristYaw,
    JointIndex::WaistYaw,
    JointIndex::WaistRoll,
    JointIndex::WaistPitch,
];

/// 模式零表示模拟器，接受所有已配置的机器模式。
pub fn mode_machine_matches(command: &msg::LowCmd, state: &msg::LowState) -> bool {
    state.mode_machine == 0 || state.mode_machine == command.mode_machine
}

pub async fn check_mode_machine(
    command: &msg::LowCmd,
    state: &mut StateSubscription<msg::LowState>,
) -> Result<bool> {
    state.wait_for_connection().await?;
    Ok(mode_machine_matches(command, &state.message()))
}

pub async fn low_cmd_publisher(factory: &ChannelFactory) -> Result<MessagePublisher<msg::LowCmd>> {
    MessagePublisher::with_prepare(
        factory,
        "rt/lowcmd",
        msg::LowCmd::default(),
        |message, _| message.update_crc(),
    )
    .await
}

pub async fn low_state_publisher(
    factory: &ChannelFactory,
) -> Result<MessagePublisher<msg::LowState>> {
    MessagePublisher::with_prepare(
        factory,
        "rt/lowstate",
        msg::LowState::default(),
        prepare_state,
    )
    .await
}

fn prepare_state(message: &mut msg::LowState, joystick: Option<&Joystick>) {
    if let Some(joystick) = joystick {
        message.wireless_remote = joystick.combine();
    }
    message.update_crc();
}

pub async fn low_state_subscription(
    factory: &ChannelFactory,
) -> Result<StateSubscription<msg::LowState>> {
    StateSubscription::new(factory, "rt/lowstate", msg::LowState::default()).await
}

pub async fn low_cmd_subscription(
    factory: &ChannelFactory,
) -> Result<StateSubscription<msg::LowCmd>> {
    StateSubscription::new(factory, "rt/lowcmd", msg::LowCmd::default()).await
}

pub async fn arm_sdk_subscription(
    factory: &ChannelFactory,
) -> Result<StateSubscription<msg::LowCmd>> {
    StateSubscription::new(factory, "rt/arm_sdk", msg::LowCmd::default()).await
}

pub async fn inspire_hand_state_subscription(
    factory: &ChannelFactory,
) -> Result<StateSubscription<go2::MotorStates>> {
    StateSubscription::new(factory, "rt/inspire/state", go2::MotorStates::default()).await
}

pub async fn dex3_left_hand_state_subscription(
    factory: &ChannelFactory,
) -> Result<StateSubscription<msg::HandState>> {
    StateSubscription::new(factory, "rt/dex3/left/state", msg::HandState::default()).await
}

pub async fn dex3_right_hand_state_subscription(
    factory: &ChannelFactory,
) -> Result<StateSubscription<msg::HandState>> {
    StateSubscription::new(factory, "rt/dex3/right/state", msg::HandState::default()).await
}

/// G1 手臂 SDK 发布器。上游不会为此主题添加底层 CRC。
pub struct ArmSdk {
    pub publisher: MessagePublisher<msg::LowCmd>,
}

impl ArmSdk {
    pub async fn new(factory: &ChannelFactory) -> Result<Self> {
        Self::with_topic(factory, "rt/arm_sdk").await
    }

    pub async fn with_topic(factory: &ChannelFactory, topic: &str) -> Result<Self> {
        Ok(Self {
            publisher: MessagePublisher::new(factory, topic, msg::LowCmd::default()).await?,
        })
    }

    pub fn set_weight(&mut self, coefficient: f32) {
        set_arm_weight(&mut self.publisher.message, coefficient);
    }

    pub fn weight(&self) -> f32 {
        arm_weight(&self.publisher.message)
    }

    pub async fn publish(&mut self) -> Result<()> {
        self.publisher.publish().await
    }

    pub async fn close(self) -> Result<()> {
        self.publisher.close().await
    }
}

pub fn set_arm_weight(command: &mut msg::LowCmd, coefficient: f32) {
    command.motor_cmd[29].q = coefficient.clamp(0.0, 1.0);
}

pub fn arm_weight(command: &msg::LowCmd) -> f32 {
    command.motor_cmd[29].q
}

#[cfg(test)]
mod tests {
    use super::ARM_JOINTS;
    use super::arm_weight;
    use super::mode_machine_matches;
    use super::msg;
    use super::prepare_state;
    use super::set_arm_weight;
    use crate::protocol::remote::Joystick;

    #[test]
    fn machine_check_accepts_simulation_and_exact_hardware_mode() {
        let command = msg::LowCmd {
            mode_machine: 5,
            ..msg::LowCmd::default()
        };
        let mut state = msg::LowState::default();
        assert!(mode_machine_matches(&command, &state));
        state.mode_machine = 5;
        assert!(mode_machine_matches(&command, &state));
        state.mode_machine = 6;
        assert!(!mode_machine_matches(&command, &state));
    }

    #[test]
    fn arm_weight_uses_reserved_joint_and_retains_crc() {
        let mut command = msg::LowCmd {
            crc: 0x12345678,
            ..msg::LowCmd::default()
        };
        for (input, expected) in [(-1.0, 0.0), (0.125, 0.125), (2.0, 1.0)] {
            set_arm_weight(&mut command, input);
            assert_eq!(arm_weight(&command), expected);
        }
        assert_eq!(command.mode_pr, 0);
        assert_eq!(command.crc, 0x12345678);
        assert_eq!(
            ARM_JOINTS.map(|joint| joint as usize),
            [
                15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 12, 13, 14
            ]
        );
    }

    #[test]
    fn state_crc_covers_combined_joystick() {
        let mut state = msg::LowState::default();
        let mut joystick = Joystick::default();
        joystick.rb.data = 1;
        prepare_state(&mut state, Some(&joystick));
        assert_eq!(state.wireless_remote[2], 1);
        assert!(state.verify_crc());
    }
}
