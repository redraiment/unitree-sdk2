//! Go2 底层发布器默认值、订阅及关节索引。
use crate::Result;
use crate::protocol::idl::go2 as msg;
use crate::protocol::remote::Joystick;
use crate::protocol::remote::RemoteData;
use crate::robot::low_level::MessagePublisher;
use crate::robot::low_level::StateSubscription;
use crate::transport::ChannelFactory;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum JointIndex {
    FrHip = 0,
    FrThigh = 1,
    FrCalf = 2,
    FlHip = 3,
    FlThigh = 4,
    FlCalf = 5,
    RrHip = 6,
    RrThigh = 7,
    RrCalf = 8,
    RlHip = 9,
    RlThigh = 10,
    RlCalf = 11,
}

/// C++ 便捷发布器的默认值。普通 IDL `Default` 仍保持全零。
pub fn low_command() -> msg::LowCmd {
    let mut command = msg::LowCmd {
        head: [0xfe, 0xef],
        level_flag: 0xff,
        ..msg::LowCmd::default()
    };
    for motor in &mut command.motor_cmd {
        motor.mode = 1;
    }
    command
}

pub async fn low_cmd_publisher(factory: &ChannelFactory) -> Result<MessagePublisher<msg::LowCmd>> {
    MessagePublisher::with_prepare(factory, "rt/lowcmd", low_command(), |message, _| {
        message.update_crc()
    })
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

pub async fn wireless_controller_publisher(
    factory: &ChannelFactory,
) -> Result<MessagePublisher<msg::WirelessController>> {
    MessagePublisher::with_prepare(
        factory,
        "rt/wirelesscontroller",
        msg::WirelessController::default(),
        prepare_controller,
    )
    .await
}

fn prepare_controller(message: &mut msg::WirelessController, joystick: Option<&Joystick>) {
    if let Some(joystick) = joystick {
        message.lx = joystick.lx.data;
        message.ly = joystick.ly.data;
        message.rx = joystick.rx.data;
        message.ry = joystick.ry.data;
        message.keys = RemoteData::from_bytes(&joystick.combine()).buttons;
    }
}

pub async fn sport_mode_state_publisher(
    factory: &ChannelFactory,
) -> Result<MessagePublisher<msg::SportModeState>> {
    MessagePublisher::new(factory, "rt/sportmodestate", msg::SportModeState::default()).await
}

pub async fn motor_cmds_publisher(
    factory: &ChannelFactory,
    topic: &str,
    count: usize,
) -> Result<MessagePublisher<msg::MotorCmds>> {
    MessagePublisher::new(
        factory,
        topic,
        msg::MotorCmds {
            cmds: vec![msg::MotorCmd::default(); count],
        },
    )
    .await
}

pub async fn motor_states_publisher(
    factory: &ChannelFactory,
    topic: &str,
    count: usize,
) -> Result<MessagePublisher<msg::MotorStates>> {
    MessagePublisher::new(
        factory,
        topic,
        msg::MotorStates {
            states: vec![msg::MotorState::default(); count],
        },
    )
    .await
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

pub async fn sport_mode_state_subscription(
    factory: &ChannelFactory,
) -> Result<StateSubscription<msg::SportModeState>> {
    StateSubscription::new(factory, "rt/sportmodestate", msg::SportModeState::default()).await
}

pub async fn motor_states_subscription(
    factory: &ChannelFactory,
    topic: &str,
    count: usize,
) -> Result<StateSubscription<msg::MotorStates>> {
    StateSubscription::new(
        factory,
        topic,
        msg::MotorStates {
            states: vec![msg::MotorState::default(); count],
        },
    )
    .await
}

pub async fn motor_cmds_subscription(
    factory: &ChannelFactory,
    topic: &str,
    count: usize,
) -> Result<StateSubscription<msg::MotorCmds>> {
    StateSubscription::new(
        factory,
        topic,
        msg::MotorCmds {
            cmds: vec![msg::MotorCmd::default(); count],
        },
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::JointIndex;
    use super::low_cmd_publisher;
    use super::low_cmd_subscription;
    use super::low_command;
    use super::msg;
    use super::prepare_controller;
    use super::prepare_state;
    use crate::protocol::remote::Joystick;

    #[test]
    fn command_defaults_match_cpp_convenience_publisher() {
        let command = low_command();
        assert_eq!(command.head, [0xfe, 0xef]);
        assert_eq!(command.level_flag, 0xff);
        assert!(
            command
                .motor_cmd
                .iter()
                .all(|motor| motor.mode == 1 && motor.q == 0.0)
        );
        assert_eq!(JointIndex::RlCalf as usize, 11);
        assert_eq!(msg::LowCmd::default().level_flag, 0);
    }

    #[test]
    fn joystick_is_included_before_crc_and_controller_uses_filtered_axes() {
        let mut joystick = Joystick::default();
        joystick.lx.data = 0.75;
        joystick.a.data = 1;
        let mut state = msg::LowState::default();
        prepare_state(&mut state, Some(&joystick));
        assert_eq!(state.wireless_remote, joystick.combine());
        assert!(state.verify_crc());
        let mut controller = msg::WirelessController::default();
        prepare_controller(&mut controller, Some(&joystick));
        assert_eq!(controller.lx, 0.75);
        assert_eq!(controller.keys, 0x100);
        prepare_controller(&mut controller, None);
        assert_eq!(controller.keys, 0x100);
    }

    #[tokio::test]
    async fn convenience_publisher_prepares_crc_and_subscription_tracks_latest() {
        use crate::transport::ChannelQos;
        use std::time::Duration;
        // 该测试校验固定主题名 `rt/lowcmd`，按进程隔离域 ID 以避开并发测试串扰。
        let domain_id = 226 + (std::process::id() % 4);
        let factory = crate::testing::transport::factory(domain_id, ChannelQos::default()).await;
        let mut subscription = low_cmd_subscription(&factory).await.unwrap();
        let mut publisher = low_cmd_publisher(&factory).await.unwrap();
        assert!(subscription.is_timeout());
        assert_eq!(publisher.topic(), "rt/lowcmd");
        publisher.message.motor_cmd[11].q = 1.25;
        publisher
            .publish_with_wait(Duration::from_secs(2))
            .await
            .unwrap();
        tokio::time::timeout(Duration::from_secs(3), subscription.wait_for_connection())
            .await
            .unwrap()
            .unwrap();
        let received = subscription.message();
        assert_eq!(received.head, [0xfe, 0xef]);
        assert_eq!(received.level_flag, 0xff);
        assert_eq!(received.motor_cmd[11].q, 1.25);
        assert!(received.motor_cmd.iter().all(|motor| motor.mode == 1));
        assert!(received.verify_crc());
        assert!(!subscription.is_timeout());
        assert!(subscription.last_update_time().is_some());
        publisher.message.motor_cmd[11].q = 2.5;
        publisher.publish().await.unwrap();
        tokio::time::timeout(Duration::from_secs(3), async {
            while subscription.message().motor_cmd[11].q != 2.5 {
                subscription.changed().await.unwrap();
            }
        })
        .await
        .unwrap();
        assert!(subscription.message().verify_crc());
        publisher.close().await.unwrap();
        subscription.close().await.unwrap();
        factory.close().await.unwrap();
    }
}
