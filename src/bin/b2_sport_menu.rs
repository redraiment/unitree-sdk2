//! 对应 `example/b2/b2_sport_client.cpp`：命令行菜单驱动的 B2 运动测试。
//!
//! 上游每 20 ms 重复下发当前指令，并用 `list` 或功能名/编号切换动作；
//! Rust 侧用独立线程读取标准输入，主循环保持 50 Hz 节奏。
//!
//! 用法：`cargo run --features b2 --bin b2_sport_menu`

#[path = "shared/menu.rs"]
mod menu;

use std::time::Duration;
use unitree_sdk2::Result;
use unitree_sdk2::robot::b2::sport::SportClient;
use unitree_sdk2::transport::ChannelFactory;

const OPTIONS: [(&str, i32); 14] = [
    ("damp", 0),
    ("balance_stand", 1),
    ("stop_move", 2),
    ("stand_down", 3),
    ("recovery_stand", 4),
    ("move", 5),
    ("switch_gait", 6),
    ("speed_level", 7),
    ("hand_stand", 8),
    ("auto_recovery_set", 9),
    ("free_walk", 11),
    ("classic_walk", 12),
    ("fast_walk", 13),
    ("euler", 14),
];

#[tokio::main]
async fn main() -> Result<()> {
    let factory = ChannelFactory::new(0).await?;
    let client = SportClient::connect(&factory).await?;
    client.transport().set_timeout(Duration::from_secs(25));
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
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

async fn run(client: &SportClient, id: i32) -> Result<()> {
    match id {
        0 => client.damp().await,
        1 => client.balance_stand().await,
        2 => client.stop_move().await,
        3 => client.stand_down().await,
        4 => client.recovery_stand().await,
        5 => client.r#move(0.0, 0.0, 0.5).await,
        6 => client.switch_gait(0).await,
        7 => client.speed_level(1).await,
        8 => client.hand_stand(true).await,
        9 => client.auto_recovery_set(true).await,
        11 => client.free_walk().await,
        12 => client.classic_walk(true).await,
        13 => client.fast_walk(true).await,
        // 与上游一致：`Euler(0.0, 0.2, 0.0)`。
        14 => client.euler(0.0, 0.2, 0.0).await,
        _ => Ok(()),
    }
}
