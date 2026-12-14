//! 对应 `example/go2/go2_sport_client.cpp`：按测试模式循环下发单条运动指令。
//!
//! 上游用编译期常量 `TEST_MODE` 选择动作，并以 5 ms 周期重复下发；
//! 这里把模式改为命令行参数，默认 `stand_down`，其余逻辑一致。
//!
//! 用法：`cargo run --features go2 --bin go2_sport -- [模式]`
//! 可选模式：`normal_stand`、`balance_stand`、`velocity_move`、`stand_down`、
//! `stand_up`、`damp`、`recovery_stand`、`sit`、`rise_sit`、`stop_move`。

use std::env;
use std::time::Duration;
use unitree_sdk2::Result;
use unitree_sdk2::protocol::idl::go2::SportModeState;
use unitree_sdk2::robot::go2::sport::SportClient;
use unitree_sdk2::transport::ChannelFactory;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    NormalStand,
    BalanceStand,
    VelocityMove,
    StandDown,
    StandUp,
    Damp,
    RecoveryStand,
    Sit,
    RiseSit,
    StopMove,
}

impl Mode {
    fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "normal_stand" => Self::NormalStand,
            "balance_stand" => Self::BalanceStand,
            "velocity_move" => Self::VelocityMove,
            "stand_down" => Self::StandDown,
            "stand_up" => Self::StandUp,
            "damp" => Self::Damp,
            "recovery_stand" => Self::RecoveryStand,
            "sit" => Self::Sit,
            "rise_sit" => Self::RiseSit,
            "stop_move" => Self::StopMove,
            _ => return None,
        })
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let mode = env::args()
        .nth(1)
        .as_deref()
        .map_or(Some(Mode::StandDown), Mode::parse)
        .expect("未知模式，请使用 normal_stand/balance_stand/velocity_move/stand_down/stand_up/damp/recovery_stand/sit/rise_sit/stop_move");

    let factory = ChannelFactory::new(0).await?;
    let client = SportClient::connect(&factory).await?;
    client.transport().set_timeout(Duration::from_secs(10));

    // 与上游一致：先订阅运动状态，用于打印初始位姿。
    let subscriber = factory
        .subscriber::<SportModeState>("rt/sportmodestate")
        .await?;
    let state = tokio::time::timeout(Duration::from_secs(1), subscriber.recv())
        .await
        .expect("等待 rt/sportmodestate 首帧超时，请检查网卡配置")?;
    println!(
        "initial position: x0: {}, y0: {}, yaw0: {}",
        state.position[0], state.position[1], state.imu_state.rpy[2]
    );

    let mut special_done = false;
    loop {
        match mode {
            Mode::NormalStand => client.stand_up().await?,
            Mode::BalanceStand => client.balance_stand().await?,
            Mode::VelocityMove => client.r#move(0.3, 0.0, 0.3).await?,
            Mode::StandDown => client.stand_down().await?,
            Mode::StandUp => client.stand_up().await?,
            Mode::Damp => client.damp().await?,
            Mode::RecoveryStand => client.recovery_stand().await?,
            Mode::Sit => {
                if !special_done {
                    client.sit().await?;
                    special_done = true;
                }
            }
            Mode::RiseSit => {
                if !special_done {
                    client.rise_sit().await?;
                    special_done = true;
                }
            }
            Mode::StopMove => client.stop_move().await?,
        }
        // 上游控制周期为 5 ms；保持同一节奏以复现连续下发行为。
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}
