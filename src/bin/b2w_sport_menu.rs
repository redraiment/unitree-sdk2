//! 对应 `example/b2w/b2w_sport_client.cpp`：命令行菜单驱动的 B2-W 运动测试。
//!
//! 与 B2 版本共用菜单机制，但选项覆盖轮式机型的位移细分：
//! 前进、横移、原地转向分成三条指令，`switch_gait` 对应 0 与 1 两档步态。
//!
//! 用法：`cargo run --features b2w --bin b2w_sport_menu`

#[path = "shared/menu.rs"]
mod menu;

use std::time::Duration;
use unitree_sdk2::Result;
use unitree_sdk2::robot::b2::sport::SportClient;
use unitree_sdk2::transport::ChannelFactory;

const OPTIONS: [(&str, i32); 10] = [
    ("damp", 0),
    ("stand_up", 1),
    ("stand_down", 2),
    ("move forward", 3),
    ("move lateral", 4),
    ("move rotate", 5),
    ("stop_move", 6),
    ("switch_gait", 7),
    ("switch_gait", 8),
    ("recovery", 9),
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

/// 一条 `Move` 指令会让机器人移动约 0.5 秒，随后自动停下。
async fn run(client: &SportClient, id: i32) -> Result<()> {
    match id {
        0 => client.damp().await,
        1 => client.stand_up().await,
        2 => client.stand_down().await,
        3 => client.r#move(0.3, 0.0, 0.0).await,
        4 => client.r#move(0.0, 0.3, 0.0).await,
        5 => client.r#move(0.0, 0.0, 0.5).await,
        6 => client.stop_move().await,
        7 => client.switch_gait(0).await,
        8 => client.switch_gait(1).await,
        9 => client.recovery_stand().await,
        _ => Ok(()),
    }
}
