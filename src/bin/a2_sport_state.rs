//! 对应 `example/a2/sport/a2_sport_state.cpp`：订阅并打印 A2 运动状态。
//!
//! 上游订阅 `rt/lf/sportmodestate`，打印位置、速度、当前模式名与进度；
//! Rust 侧按同一字段顺序输出，模式名取自上游的 FSM 字符串表。
//!
//! 用法：`cargo run --features a2 --bin a2_sport_state`

use unitree_sdk2::Result;
use unitree_sdk2::protocol::idl::go2::SportModeState;
use unitree_sdk2::transport::ChannelFactory;

const TOPIC_HIGHSTATE: &str = "rt/lf/sportmodestate";

const FSM_STATE_STR: [&str; 14] = [
    "PASSIVE",
    "STAND_DOWN",
    "STAND_UP",
    "DEFAULT_MODE",
    "RUNNING_MODE",
    "CLIMB_MODE",
    "LEFT_SIDE_GAIT",
    "RIGHT_SIDE_GAIT",
    "HANDSTAND",
    "BIPED_STAND",
    "FRONT_FLIP",
    "BACK_FLIP",
    "RECOVERY",
    "BASE_HEIGHT_CTRL",
];

#[tokio::main]
async fn main() -> Result<()> {
    let factory = ChannelFactory::new(0).await?;
    let subscriber = factory
        .subscriber::<SportModeState>(TOPIC_HIGHSTATE)
        .await?;

    loop {
        let state = subscriber.recv().await?;
        println!(
            "Position: {}, {}, {}",
            state.position[0], state.position[1], state.position[2]
        );
        println!(
            "Velocity: {}, {}, {}",
            state.velocity[0], state.velocity[1], state.velocity[2]
        );
        println!("Mode: {}", fsm_name(state.mode));
        println!("Progress: {}", state.progress);
    }
}

fn fsm_name(mode: u8) -> &'static str {
    FSM_STATE_STR
        .get(mode as usize)
        .copied()
        .unwrap_or("UNKNOWN")
}
