//! 对应 `example/h1/high_level/h1_loco_client_example.cpp`：按命令行参数逐条执行 H1 运动指令。
//!
//! `switch_move_mode` 与 `shake_hand` 在上游也是带内部状态的调用，因此客户端需要可变借用。
//!
//! 用法示例：
//! `cargo run --features h1 --bin h1_loco -- --damp`
//! `cargo run --features h1 --bin h1_loco -- --start --move=0.3,0,0`
//! `cargo run --features h1 --bin h1_loco -- --get_odom`

use std::time::Duration;
use unitree_sdk2::Result;
use unitree_sdk2::robot::h1::loco::LocoClient;
use unitree_sdk2::transport::ChannelFactory;

#[path = "shared/cli.rs"]
mod cli;

#[tokio::main]
async fn main() -> Result<()> {
    let commands = cli::parse_commands();
    if commands.is_empty() {
        cli::print_usage(
            "h1_loco",
            &["damp", "start", "move=0.3,0,0", "set_velocity=0.3,0,0.2,2"],
        );
        return Ok(());
    }

    let factory = ChannelFactory::new(0).await?;
    let mut client = LocoClient::connect(&factory).await?;
    client.transport().set_timeout(Duration::from_secs(10));

    for command in &commands {
        println!(
            "Processing command: [{}] with param: [{}] ...",
            command.key, command.value
        );
        run(&mut client, command).await?;
        println!("Done!");
    }

    factory.close().await
}

async fn run(client: &mut LocoClient, command: &cli::Command) -> Result<()> {
    match command.key.as_str() {
        "network_interface" => {}
        "get_fsm_id" => println!("current fsm_id: {}", client.get_fsm_id().await?),
        "get_fsm_mode" => println!("current fsm_mode: {}", client.get_fsm_mode().await?),
        "get_balance_mode" => {
            println!("current balance_mode: {}", client.get_balance_mode().await?)
        }
        "get_swing_height" => {
            println!("current swing_height: {}", client.get_swing_height().await?)
        }
        "get_stand_height" => {
            println!("current stand_height: {}", client.get_stand_height().await?)
        }
        "get_phase" => println!("current phase: {:?}", client.get_phase().await?),
        "enable_odom" => {
            client.enable_odom().await?;
            println!("Send enable odom signal");
        }
        "disable_odom" => {
            client.disable_odom().await?;
            println!("Send disable odom signal");
        }
        "get_odom" => {
            let odometry = client.get_odom().await?;
            println!(
                "Get Odom: ({}, {}, {})",
                odometry.x, odometry.y, odometry.yaw
            );
        }
        "set_fsm_id" => {
            let Some(fsm_id) = cli::int(command) else {
                return Ok(());
            };
            client.set_fsm_id(fsm_id).await?;
            println!("set fsm_id to {fsm_id}");
        }
        "set_balance_mode" => {
            let Some(mode) = cli::int(command) else {
                return Ok(());
            };
            client.set_balance_mode(mode).await?;
            println!("set balance_mode to {mode}");
        }
        "set_swing_height" => {
            let Some(height) = cli::float(command) else {
                return Ok(());
            };
            client.set_swing_height(height).await?;
            println!("set swing_height to {height}");
        }
        "set_stand_height" => {
            let Some(height) = cli::float(command) else {
                return Ok(());
            };
            client.set_stand_height(height).await?;
            println!("set stand_height to {height}");
        }
        "set_task_id" => {
            let Some(task_id) = cli::int(command) else {
                return Ok(());
            };
            client.set_task_id(task_id).await?;
            println!("set task_id to {task_id}");
        }
        "set_velocity" => {
            let values = cli::floats(command);
            let (vx, vy, omega, duration) = match values.as_slice() {
                [vx, vy, omega] => (*vx, *vy, *omega, 1.0),
                [vx, vy, omega, duration] => (*vx, *vy, *omega, *duration),
                _ => {
                    eprintln!(
                        "Invalid param size for method SetVelocity: {}",
                        values.len()
                    );
                    return Ok(());
                }
            };
            client.set_velocity(vx, vy, omega, duration).await?;
            println!("set velocity to {}", command.value);
        }
        "set_phase" => {
            let values = cli::floats(command);
            if values.len() != 2 {
                eprintln!("Invalid param size for method SetPhase: {}", values.len());
                return Ok(());
            }
            client.set_phase(&values).await?;
            println!("set phase to {}", command.value);
        }
        "set_target_pos" => {
            let values = cli::floats(command);
            let [x, y, yaw] = values.as_slice() else {
                eprintln!(
                    "Invalid param size for method SetTargetPos: {}",
                    values.len()
                );
                return Ok(());
            };
            client.set_target_pos(*x, *y, *yaw, false).await?;
            println!("set_target_pos: {}", command.value);
        }
        "set_target_pos_relative" => {
            let values = cli::floats(command);
            let [x, y, yaw] = values.as_slice() else {
                eprintln!(
                    "Invalid param size for method SetTargetPos: {}",
                    values.len()
                );
                return Ok(());
            };
            client.set_target_pos(*x, *y, *yaw, true).await?;
            println!("set_target_pos: {}", command.value);
        }
        "damp" => client.damp().await?,
        "start" => client.start().await?,
        "stand_up" => client.stand_up().await?,
        "zero_torque" => client.zero_torque().await?,
        "stop_move" => client.stop_move().await?,
        "high_stand" => client.high_stand().await?,
        "low_stand" => client.low_stand().await?,
        "balance_stand" => client.balance_stand().await?,
        "continous_gait" => {
            let Some(enabled) = cli::boolean(command) else {
                return Ok(());
            };
            client.continuous_gait(enabled).await?;
        }
        "switch_move_mode" => {
            let Some(continuous_move) = cli::boolean(command) else {
                return Ok(());
            };
            client.switch_move_mode(continuous_move);
        }
        "move" => {
            let values = cli::floats(command);
            let [vx, vy, omega] = values.as_slice() else {
                eprintln!("Invalid param size for method Move: {}", values.len());
                return Ok(());
            };
            client.r#move(*vx, *vy, *omega).await?;
        }
        "set_next_foot" => {
            // 上游约定 0 表示左脚，1 表示右脚。
            let Some(foot) = cli::int(command) else {
                return Ok(());
            };
            client.set_next_foot(foot == 0).await?;
        }
        "shake_hand" => {
            client.shake_hand(0).await?;
            println!("Shake hand starts! Waiting for 10 s for ending");
            tokio::time::sleep(Duration::from_secs(10)).await;
            println!("Shake hand ends!");
            client.shake_hand(1).await?;
        }
        "wave_hand" => {
            client.wave_hand().await?;
            println!("wave hand");
        }
        other => println!("unknown command: {other}，已跳过"),
    }
    Ok(())
}
