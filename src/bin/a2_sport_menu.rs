//! 对应 `example/a2/sport/a2_sport_client.cpp`：命令行菜单驱动的 A2 运动测试。
//!
//! 覆盖 23 个选项：基础站姿/移动、侧向步态、倒立、前后空翻、位姿与欧拉角，
//! 以及示例末尾的方形轨迹与圆形轨迹（`Trajectory`，外部定位反馈模式 1）。
//! 主循环保持上游 50 Hz 的重复下发节奏。
//!
//! 用法：`cargo run --features a2 --bin a2_sport_menu`

#[path = "shared/menu.rs"]
mod menu;

use std::f32::consts::PI;
use std::time::Duration;
use unitree_sdk2::Result;
use unitree_sdk2::robot::a2::sport::PathPoint;
use unitree_sdk2::robot::a2::sport::SportClient;
use unitree_sdk2::robot::a2::sport::TrajectoryFeedback;
use unitree_sdk2::transport::ChannelFactory;

const OPTIONS: [(&str, i32); 23] = [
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
    ("reset_estimator", 20),
    ("square_trajectory", 21),
    ("circle_trajectory", 22),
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
        20 => client.reset_estimator().await,
        21 => client.trajectory(&square_path(), feedback()).await,
        22 => client.trajectory(&circle_path(), feedback()).await,
        _ => Ok(()),
    }
}

/// 与上游一致：使用外部定位反馈模式 1。
fn feedback() -> TrajectoryFeedback {
    TrajectoryFeedback {
        mode: 1,
        ..TrajectoryFeedback::default()
    }
}

/// 1 m × 1 m 方形轨迹，含加减速过程，总时长 16 秒。
fn square_path() -> Vec<PathPoint> {
    let samples: [(f32, f32, f32); 32] = [
        (0.0, 0.00, 0.0),
        (0.5, 0.03, 0.0),
        (1.0, 0.12, 0.0),
        (1.5, 0.28, 0.0),
        (2.0, 0.45, 0.0),
        (2.5, 0.62, 0.0),
        (3.0, 0.78, 0.0),
        (3.5, 0.94, 0.0),
        (4.0, 1.00, 0.0),
        (4.5, 1.00, 0.03),
        (5.0, 1.00, 0.12),
        (5.5, 1.00, 0.28),
        (6.0, 1.00, 0.45),
        (6.5, 1.00, 0.62),
        (7.0, 1.00, 0.78),
        (7.5, 1.00, 0.94),
        (8.0, 1.00, 1.00),
        (8.5, 0.97, 1.00),
        (9.0, 0.90, 1.00),
        (9.5, 0.78, 1.00),
        (10.0, 0.62, 1.00),
        (10.5, 0.45, 1.00),
        (11.0, 0.28, 1.00),
        (11.5, 0.12, 1.00),
        (12.0, 0.03, 1.00),
        (13.0, 0.00, 1.00),
        (13.5, 0.00, 0.94),
        (14.0, 0.00, 0.78),
        (14.5, 0.00, 0.55),
        (15.0, 0.00, 0.00),
        (15.5, 0.00, 0.00),
        (16.0, 0.00, 0.00),
    ];
    samples
        .iter()
        .map(|(t, x, y)| PathPoint {
            t_from_start: *t,
            x: *x,
            y: *y,
            yaw: 0.0,
        })
        .collect()
}

/// 半径 1 m、圆心 (0, 1) 的逆时针圆形轨迹，总时长 20 秒。
fn circle_path() -> Vec<PathPoint> {
    const RADIUS: f32 = 1.0;
    const CENTER_Y: f32 = 1.0;
    const TOTAL_TIME: f32 = 20.0;
    const N: usize = 36;

    let accel = 0.25 * TOTAL_TIME;
    let cruise = 0.5 * TOTAL_TIME;
    let decel = 0.25 * TOTAL_TIME;
    let mut path = Vec::with_capacity(N + 1);
    for index in 0..=N {
        let fraction = index as f32 / N as f32;
        let time = if fraction <= 0.25 {
            accel * (fraction / 0.25)
        } else if fraction <= 0.75 {
            accel + cruise * ((fraction - 0.25) / 0.5)
        } else {
            accel + cruise + decel * ((fraction - 0.75) / 0.25)
        };
        let angle = -PI / 2.0 + 2.0 * PI * fraction;
        path.push(PathPoint {
            t_from_start: time,
            x: RADIUS * angle.cos(),
            y: CENTER_Y + RADIUS * angle.sin(),
            yaw: 0.0,
        });
    }
    path
}
