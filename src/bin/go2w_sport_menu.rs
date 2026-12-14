//! 对应 `example/go2w/go2w_sport_client.cpp`：命令行菜单驱动的 Go2-W 运动测试。
//!
//! 上游在 50 Hz 循环里读取 `list`、功能名或编号，并持续重复下发同一指令。
//! Rust 侧把标准输入交给独立线程，主循环用 20 ms 周期重发当前指令，
//! 与上游“Ctrl+C 前一直重复下发”的语义相同。
//!
//! 用法：`cargo run --features go2w --bin go2w_sport_menu`

#[path = "shared/menu.rs"]
mod menu;

use std::time::Duration;
use unitree_sdk2::Result;
use unitree_sdk2::protocol::idl::go2::SportModeState;
use unitree_sdk2::robot::go2::sport::SportClient;
use unitree_sdk2::transport::ChannelFactory;

const OPTIONS: [(&str, i32); 10] = [
    ("damp", 0),
    ("stand_up", 1),
    ("stand_down", 2),
    ("move", 3),
    ("stop_move", 4),
    ("speed_level", 5),
    ("switch_gait", 6),
    ("get_state", 7),
    ("recovery", 8),
    ("balance", 9),
];

#[tokio::main]
async fn main() -> Result<()> {
    let factory = ChannelFactory::new(0).await?;
    // 轮式机型使用小写命名空间下的运动状态主题。
    let subscriber = factory
        .subscriber::<SportModeState>("rt/lf/sportmodestate")
        .await?;
    let client = SportClient::connect(&factory).await?;
    client.transport().set_timeout(Duration::from_secs(20));
    let input = menu::spawn_input();
    let mut selected = 1_i32;

    println!("Input \"list \" to list all test option ...");
    let mut failures = 0_u64;
    loop {
        if let Some(line) = menu::poll_input(&input) {
            if line == "list" {
                menu::print_options(&OPTIONS);
            } else if let Some(id) = menu::find_id(&OPTIONS, &line) {
                selected = id;
                println!("Test: {}, test_id: {id}", menu::name_of(&OPTIONS, id));
            }
        }

        match run(&client, selected).await {
            Ok(()) => {
                failures = 0;
                println!("Request successed: {}", menu::name_of(&OPTIONS, selected));
            }
            Err(error) => {
                failures += 1;
                println!(
                    "Request error for: {}, error: {error}, count: {failures}",
                    menu::name_of(&OPTIONS, selected)
                );
            }
        }
        // 订阅端只保留最新运动状态，与上游 50 Hz 节奏一致。
        tokio::select! {
            _ = tokio::time::sleep(Duration::from_millis(20)) => {},
            _ = subscriber.recv() => {},
        }
    }
}

async fn run(client: &SportClient, id: i32) -> Result<()> {
    match id {
        0 => client.damp().await,
        1 => client.stand_up().await,
        2 => client.stand_down().await,
        // 一次 Move 让机器人移动 1 秒，期间无新请求会自动停下。
        3 => client.r#move(0.5, 0.0, 0.0).await,
        4 => client.stop_move().await,
        5 => client.speed_level(1).await,
        8 => client.recovery_stand().await,
        9 => client.balance_stand().await,
        _ => Ok(()),
    }
}
