//! R1 手臂 SDK 关节选择及整数百分比权重编码。
use crate::Result;
use crate::protocol::idl::hg::LowCmd;
use crate::robot::low_level::MessagePublisher;
use crate::transport::ChannelFactory;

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
    WaistRoll = 12,
    WaistYaw = 13,
    LeftShoulderPitch = 15,
    LeftShoulderRoll = 16,
    LeftShoulderYaw = 17,
    LeftElbow = 18,
    LeftWristRoll = 19,
    RightShoulderPitch = 22,
    RightShoulderRoll = 23,
    RightShoulderYaw = 24,
    RightElbow = 25,
    RightWristRoll = 26,
    HeadPitch = 29,
    HeadYaw = 30,
}

pub const ARM_JOINTS: [JointIndex; 13] = [
    JointIndex::LeftShoulderPitch,
    JointIndex::LeftShoulderRoll,
    JointIndex::LeftShoulderYaw,
    JointIndex::LeftElbow,
    JointIndex::LeftWristRoll,
    JointIndex::RightShoulderPitch,
    JointIndex::RightShoulderRoll,
    JointIndex::RightShoulderYaw,
    JointIndex::RightElbow,
    JointIndex::RightWristRoll,
    JointIndex::WaistYaw,
    JointIndex::HeadPitch,
    JointIndex::HeadYaw,
];

pub struct ArmSdk {
    pub publisher: MessagePublisher<LowCmd>,
}

impl ArmSdk {
    pub const JOINTS: [JointIndex; 13] = ARM_JOINTS;

    pub async fn new(factory: &ChannelFactory) -> Result<Self> {
        Self::with_topic(factory, "rt/arm_sdk").await
    }

    pub async fn with_topic(factory: &ChannelFactory, topic: &str) -> Result<Self> {
        Ok(Self {
            publisher: MessagePublisher::new(factory, topic, LowCmd::default()).await?,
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

pub fn set_arm_weight(command: &mut LowCmd, coefficient: f32) {
    // C++ 在限幅前先转换为 int；在 0.999 处可观察到截断行为。
    command.mode_pr = ((coefficient * 100.0) as i32).clamp(0, 100) as u8;
}

pub fn arm_weight(command: &LowCmd) -> f32 {
    (f64::from(command.mode_pr) / 100.0) as f32
}

#[cfg(test)]
mod tests {
    use super::ARM_JOINTS;
    use super::LowCmd;
    use super::arm_weight;
    use super::set_arm_weight;

    #[test]
    fn weight_quantization_and_joint_gaps_match_cpp() {
        let mut command = LowCmd::default();
        for (input, percent) in [(-2.0, 0), (0.129, 12), (0.999, 99), (2.0, 100)] {
            set_arm_weight(&mut command, input);
            assert_eq!(command.mode_pr, percent);
            assert_eq!(arm_weight(&command), (f64::from(percent) / 100.0) as f32);
        }
        assert_eq!(command.motor_cmd[29].q, 0.0);
        assert_eq!(
            ARM_JOINTS.map(|joint| joint as usize),
            [15, 16, 17, 18, 19, 22, 23, 24, 25, 26, 13, 29, 30]
        );
    }
}
