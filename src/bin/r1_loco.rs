//! 对应 `example/r1/high_level/r1_loco_client_example.cpp`：按命令行参数逐条执行 R1 运动指令。
//!
//! 用法示例：
//! `cargo run --features r1 --bin r1_loco -- --damp`
//! `cargo run --features r1 --bin r1_loco -- --stand_up --move=0.3,0,0`
//! `cargo run --features r1 --bin r1_loco -- --lie_down --get_up`

use std::time::Duration;
use unitree_sdk2::Result;
use unitree_sdk2::robot::r1::loco::LocoClient;
use unitree_sdk2::transport::ChannelFactory;

#[path = "shared/cli.rs"]
mod cli;

#[tokio::main]
async fn main() -> Result<()> {
    let commands = cli::parse_commands();
    if commands.is_empty() {
        cli::print_usage(
            "r1_loco",
            &[
                "damp",
                "start",
                "stand_up",
                "lie_down",
                "get_up",
                "zero_torque",
                "stop_move",
                "set_velocity=0.3,0,0.2,2",
                "move=0.3,0,0.2",
                "set_fsm_id=4",
                "set_speed_mode=1",
                "switch_move_mode=true",
            ],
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
        "set_fsm_id" => {
            let Some(fsm_id) = cli::int(command) else {
                return Ok(());
            };
            client.set_fsm_id(fsm_id).await?;
            println!("set fsm_id to {fsm_id}");
        }
        "set_velocity" => {
            let param = cli::floats(command);
            let (vx, vy, omega, duration) = match param.as_slice() {
                [vx, vy, omega] => (*vx, *vy, *omega, 1.0),
                [vx, vy, omega, duration] => (*vx, *vy, *omega, *duration),
                _ => {
                    eprintln!("Invalid param size for method SetVelocity: {}", param.len());
                    return Ok(());
                }
            };
            client.set_velocity(vx, vy, omega, duration).await?;
            println!("set velocity to {}, {}, {}, {}", vx, vy, omega, duration);
        }
        "damp" => client.damp().await?,
        "start" => client.start().await?,
        "stand_up" => client.stand_up().await?,
        "lie_down" => client.lie_down().await?,
        "get_up" => client.get_up().await?,
        "zero_torque" => client.zero_torque().await?,
        "stop_move" => client.stop_move().await?,
        "switch_move_mode" => {
            let Some(flag) = cli::boolean(command) else {
                return Ok(());
            };
            client.switch_move_mode(flag);
        }
        "move" => {
            let param = cli::floats(command);
            let [vx, vy, omega] = param.as_slice() else {
                eprintln!("Invalid param size for method Move: {}", param.len());
                return Ok(());
            };
            client.r#move(*vx, *vy, *omega).await?;
        }
        "set_speed_mode" => {
            let Some(mode) = cli::int(command) else {
                return Ok(());
            };
            client.set_speed_mode(mode).await?;
            println!("set speed mode to {mode}");
        }
        other => eprintln!("unknown command: {other}"),
    }

    Ok(())
}
