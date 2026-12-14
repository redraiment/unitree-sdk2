//! G1D/H2D 腰部单关节往复的共用实现，对应 `g1d_waist_example.cpp` 与
//! `h2d_waist_example.cpp`（仅提示文案不同）。
//!
//! 腰部走独立主题：指令 `rt/waistpitchcmd`、状态 `rt/waistpitchstate`；
//! 等待到位期间仍按 10 ms 周期持续下发同一条指令，否则控制器会因指令中断而退出。

#![allow(dead_code)]

use std::time::Duration;
use unitree_sdk2::Result;
use unitree_sdk2::protocol::idl::hg;
use unitree_sdk2::robot::low_level::MessagePublisher;
use unitree_sdk2::robot::low_level::StateSubscription;
use unitree_sdk2::transport::ChannelFactory;

const CMD_TOPIC: &str = "rt/waistpitchcmd";
const STATE_TOPIC: &str = "rt/waistpitchstate";
/// 到位判据 0.05 rad，与上游一致。
const TOLERANCE: f32 = 0.05;
const PERIOD: Duration = Duration::from_millis(10);

pub async fn run(factory: &ChannelFactory) -> Result<()> {
    let command = hg::MotorCmd {
        mode: 1,
        q: 0.0,
        dq: 0.0,
        tau: 0.0,
        kp: 500.0,
        kd: 12.0,
        ..Default::default()
    };

    let mut publisher = MessagePublisher::new(factory, CMD_TOPIC, command.clone()).await?;
    let mut state = StateSubscription::new(factory, STATE_TOPIC, hg::MotorState::default()).await?;
    state.wait_for_connection().await?;

    // 先回到零位。
    move_until(&mut publisher, &mut state, 0.0).await?;
    println!("Reached q: 0");

    loop {
        for target in [0.8_f32, 0.0] {
            publisher.message.q = target;
            move_until(&mut publisher, &mut state, target).await?;
            println!("Reached q: {target}");
        }
    }
}

/// 保持发布当前指令，直到关节进入容差范围。
async fn move_until(
    publisher: &mut MessagePublisher<hg::MotorCmd>,
    state: &mut StateSubscription<hg::MotorState>,
    target: f32,
) -> Result<()> {
    while (state.message().q - target).abs() > TOLERANCE {
        publisher.publish().await?;
        tokio::time::sleep(PERIOD).await;
    }
    Ok(())
}
