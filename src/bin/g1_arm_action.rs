//! 对应 `example/g1/high_level/g1_arm_action_example.cpp`：执行 G1 预置手臂动作。
//!
//! 上游用 `boost::program_options` 提供 `--list`、`--id`、`--name`、`--stop` 四个入口；
//! 这里用 `--list`/`--id=`/`--name=`/`--stop` 等价的手写解析，避免引入额外依赖。
//!
//! 注意：预置动作仅在 fsm_id 为 500/501/801 时可用，
//! 801 状态下还要求 fsm_mode 为 0 或 3，可先订阅 `rt/sportmodestate` 确认。
//!
//! 用法：`cargo run --features g1 --bin g1_arm_action -- [--list | --id=1 | --name=动作名 | --stop]`

use std::env;
use std::time::Duration;
use unitree_sdk2::Result;
use unitree_sdk2::robot::g1::arm::ArmActionClient;
use unitree_sdk2::robot::g1::arm::UT_ROBOT_ARM_ACTION_ERR_ARMSDK;
use unitree_sdk2::robot::g1::arm::UT_ROBOT_ARM_ACTION_ERR_HOLDING;
use unitree_sdk2::robot::g1::arm::UT_ROBOT_ARM_ACTION_ERR_INVALID_ACTION_ID;
use unitree_sdk2::robot::g1::arm::UT_ROBOT_ARM_ACTION_ERR_INVALID_FSM_ID;
use unitree_sdk2::transport::ChannelFactory;

#[tokio::main]
async fn main() -> Result<()> {
    println!(" --- Unitree Robotics --- ");
    println!("     G1 Arm Action Example      ");

    let arguments: Vec<String> = env::args().skip(1).collect();
    if arguments.is_empty() || arguments.iter().any(|argument| argument == "--help") {
        println!("Unitree G1 Arm Action Example.");
        println!("  --list          列出全部预置动作");
        println!("  --id=<动作编号>  执行预置动作，0 等同于 --list");
        println!("  --name=<动作名>  执行自定义动作");
        println!("  --stop          停止当前自定义动作");
        return Ok(());
    }

    let factory = ChannelFactory::new(0).await?;
    let client = ArmActionClient::connect(&factory).await?;
    // 预置动作都在 10 秒内完成，自定义动作可能更久。
    client.transport().set_timeout(Duration::from_secs(10));

    if arguments.iter().any(|argument| argument == "--list")
        || arguments.iter().any(|argument| argument == "--id=0")
    {
        match client.get_action_list().await {
            Ok(list) => println!("Available actions:\n{list}"),
            Err(error) => eprintln!("Failed to get action list, error: {error}"),
        }
    } else if let Some(id) = find_value(&arguments, "--id=") {
        let action_id: i32 = match id.parse() {
            Ok(id) => id,
            Err(_) => {
                eprintln!("invalid action id: {id}");
                return Ok(());
            }
        };
        if let Err(error) = client.execute_action(action_id).await {
            describe_error(&error);
        }
    } else if let Some(name) = find_value(&arguments, "--name=") {
        if let Err(error) = client.execute_custom_action(name).await {
            println!("Execute custom action failed, error: {error}");
        }
    } else if arguments.iter().any(|argument| argument == "--stop") {
        client.stop_custom_action().await?;
        println!("custom action stopped");
    }

    factory.close().await
}

fn find_value<'a>(arguments: &'a [String], prefix: &str) -> Option<&'a str> {
    arguments
        .iter()
        .find_map(|argument| argument.strip_prefix(prefix))
}

/// 与上游一致：把协议错误码翻译成可操作的提示。
fn describe_error(error: &unitree_sdk2::Error) {
    match error.code() {
        UT_ROBOT_ARM_ACTION_ERR_ARMSDK => println!("手臂 SDK 正在占用，无法执行动作"),
        UT_ROBOT_ARM_ACTION_ERR_HOLDING => println!("机器人当前处于保持姿态状态，无法执行动作"),
        UT_ROBOT_ARM_ACTION_ERR_INVALID_ACTION_ID => println!("动作编号不存在"),
        UT_ROBOT_ARM_ACTION_ERR_INVALID_FSM_ID => {
            println!("The actions are only supported in fsm id 500 / 501 / 801");
            println!("You can subscribe the topic rt/sportmodestate to check the fsm id.");
            println!(
                "And in the state 801, the actions are only supported in the fsm mode 0 or 3."
            );
        }
        _ => eprintln!("Execute action failed, error: {error}"),
    }
}
