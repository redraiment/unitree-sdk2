//! 对应 `example/as2/sport/as2_sport_client.cpp`：命令行菜单驱动的 AS2 运动测试。
//!
//! 在 A2 的基础上增加了 AS2 独有的动作：摇杆切换、双足站立、右侧步态、
//! 问候、比心、撑地、舞蹈、握手、伸展、坐下、前跳、俯卧撑与向上跳。
//! 主循环保持上游 50 Hz 的重复下发节奏。
//!
//! 用法：`cargo run --features as2 --bin as2_sport_menu`

#[path = "shared/menu.rs"]
mod menu;

use std::time::Duration;
use unitree_sdk2::Result;
use unitree_sdk2::robot::as2::sport::SportClient;
use unitree_sdk2::transport::ChannelFactory;

const OPTIONS: [(&str, i32); 37] = [
    ("damp", 0),
    ("balance_stand", 1),
    ("stop_move", 2),
    ("stand_down", 3),
    ("recovery_stand", 4),
    ("move", 5),
    ("switch_gait", 6),
    ("speed_level", 7),
    ("get_state", 8),
    ("recovery_switch", 9),
    ("body_height", 10),
    ("stand_up", 11),
    ("enter_leftside_gait", 12),
    ("exit_leftside_gait", 13),
    ("enter_handstand", 14),
    ("exit_handstand", 15),
    ("front_flip", 16),
    ("back_flip", 17),
    ("pose", 18),
    ("euler", 19),
    ("switch_joystick", 20),
    ("enter_biped_stand", 21),
    ("exit_biped_stand", 22),
    ("enter_rightside_gait", 23),
    ("exit_rightside_gait", 24),
    ("greeting", 25),
    ("heart", 26),
    ("content", 27),
    ("dance1", 28),
    ("dance2", 29),
    ("handshake", 30),
    ("stretch", 31),
    ("enter_sit", 32),
    ("exit_sit", 33),
    ("front_jump", 34),
    ("push_up", 35),
    ("up_jump", 36),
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
        8 => {
            let state = client.get_state().await?;
            for key in [
                "fsm_id",
                "fsm_name",
                "speed_level",
                "auto_recovery_switch",
                "process_state",
            ] {
                println!("{key}: {}", state.get(key).map_or("", String::as_str));
            }
            Ok(())
        }
        9 => client.set_auto_recovery(0).await,
        10 => client.body_height(0.3).await,
        11 => client.stand_up().await,
        12 => client.left_side_gait(1).await,
        13 => client.left_side_gait(0).await,
        14 => client.hand_stand(1).await,
        15 => client.hand_stand(0).await,
        16 => client.front_flip().await,
        17 => client.back_flip().await,
        18 => client.body_position(0.2, 0.2, -0.2, 0.2).await,
        19 => client.euler(0.2, 0.3, 0.3).await,
        20 => client.switch_joystick(0).await,
        21 => client.biped_stand(1).await,
        22 => client.biped_stand(0).await,
        23 => client.right_side_gait(1).await,
        24 => client.right_side_gait(0).await,
        25 => client.greeting().await,
        26 => client.heart().await,
        27 => client.content().await,
        28 => client.dance1().await,
        29 => client.dance2().await,
        30 => client.handshake().await,
        31 => client.stretch().await,
        32 => client.sit(1).await,
        33 => client.sit(0).await,
        34 => client.front_jump().await,
        35 => client.push_up().await,
        36 => client.up_jump().await,
        _ => Ok(()),
    }
}
