//! 对应 `example/g1/high_level/g1_loco_client_example.cpp`：按命令行参数逐条执行 G1 运动指令。
//!
//! 参数按书写顺序执行（上游按字典序，见 `shared/cli.rs` 说明）。
//!
//! 用法示例：
//! `cargo run --features g1 --bin g1_loco -- --damp`
//! `cargo run --features g1 --bin g1_loco -- --start --move=0.3,0,0`
//! `cargo run --features g1 --bin g1_loco -- --set_velocity=0.3,0,0.2,2`

use std::time::Duration;
use unitree_sdk2::Result;
use unitree_sdk2::robot::g1::loco::LocoClient;
use unitree_sdk2::transport::ChannelFactory;

#[path = "shared/cli.rs"]
mod cli;

#[tokio::main]
async fn main() -> Result<()> {
    let commands = cli::parse_commands();
    if commands.is_empty() {
        cli::print_usage(
            "g1_loco",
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
        "get_mimic_motion" => println!("Mimic motion: {}", client.get_mimic_motion().await?),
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
        "set_speed_mode" => {
            let Some(mode) = cli::int(command) else {
                return Ok(());
            };
            client.set_speed_mode(mode).await?;
            println!("set speed mode to {mode}");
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
        "move" => {
            let values = cli::floats(command);
            let [vx, vy, omega] = values.as_slice() else {
                eprintln!("Invalid param size for method Move: {}", values.len());
                return Ok(());
            };
            client.r#move(*vx, *vy, *omega).await?;
        }
        "damp" => client.damp().await?,
        "start" => client.start().await?,
        "squat" => client.squat().await?,
        "sit" => client.sit().await?,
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
        "shake_hand" => {
            client.shake_hand(0).await?;
            println!("Shake hand starts! Waiting for 10 s for ending");
            tokio::time::sleep(Duration::from_secs(10)).await;
            println!("Shake hand ends!");
            client.shake_hand(1).await?;
        }
        "wave_hand" => {
            client.wave_hand(false).await?;
            println!("wave hand");
        }
        "wave_hand_with_turn" => {
            client.wave_hand(true).await?;
            println!("wave hand with turn");
        }
        other => println!("unknown command: {other}，已跳过"),
    }
    Ok(())
}
