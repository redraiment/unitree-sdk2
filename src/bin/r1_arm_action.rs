//! 对应 `example/r1/high_level/r1_arm_action_example.cpp`：执行 R1 预置/自定义手臂动作。
//!
//! R1 的上臂动作服务与 G1 共用服务名 `arm` 与前四个 API ID，但版本号为 `1.0.0.0`、
//! 动作表与错误码更丰富，因此上游直接用裸 `Client` 调用。这里同样用通用
//! `RpcClient`，不引入机型专用封装。
//!
//! 用法：`cargo run --features r1 --bin r1_arm_action -- [--list | --id=27 | --name=动作名 | --stop]`
//!
//! 注意：预置动作是阻塞调用，返回时动作才播完；部分动作结束后会保持姿态，
//! 需再发 `--id=99` 释放。

use std::env;
use std::time::Duration;
use unitree_sdk2::Result;
use unitree_sdk2::protocol::rpc::RpcClient;
use unitree_sdk2::transport::ChannelFactory;

const SERVICE_NAME: &str = "arm";
const API_VERSION: &str = "1.0.0.0";

const API_ID_EXECUTE_ACTION: i32 = 7106;
const API_ID_GET_ACTION_LIST: i32 = 7107;
const API_ID_EXECUTE_CUSTOM_ACTION: i32 = 7108;
const API_ID_STOP_CUSTOM_ACTION: i32 = 7113;

const API_IDS: [(i32, i32); 4] = [
    (API_ID_EXECUTE_ACTION, 1),
    (API_ID_GET_ACTION_LIST, 1),
    (API_ID_EXECUTE_CUSTOM_ACTION, 1),
    (API_ID_STOP_CUSTOM_ACTION, 1),
];

const ERR_COMMON: i32 = 7399;
const ERR_ARMSDK_OCCUPIED: i32 = 7400;
const ERR_HOLDING: i32 = 7401;
const ERR_INVALID_ACTION_ID: i32 = 7402;
const ERR_LOAD_ACTION_FILE: i32 = 7403;
const ERR_INVALID_FSM_ID: i32 = 7404;
const ERR_ACTION_FILE_EXIST: i32 = 7405;
const ERR_LOW_BATTERY: i32 = 7406;
const ERR_MOTOR: i32 = 7407;

#[tokio::main]
async fn main() -> Result<()> {
    println!(" --- Unitree Robotics --- ");
    println!("     R1 Arm Action Example      ");

    let arguments: Vec<String> = env::args().skip(1).collect();
    if arguments.len() < 2 || arguments.iter().any(|argument| argument == "--help") {
        print_usage();
        return Ok(());
    }

    let factory = ChannelFactory::new(0).await?;
    let client =
        RpcClient::connect(&factory, SERVICE_NAME, API_VERSION, API_IDS.iter().copied()).await?;
    // 预置动作与自定义动作都可能很长，超时要大于动作时长。
    client.set_timeout(Duration::from_secs(10));

    if arguments.iter().any(|argument| argument == "--list") {
        match client.call(API_ID_GET_ACTION_LIST, String::new()).await {
            Ok(list) => println!("Available actions:\n{list}"),
            Err(error) => describe_error(&error),
        }
    } else if let Some(id) = find_value(&arguments, "--id=") {
        let action_id: i32 = match id.parse() {
            Ok(id) => id,
            Err(_) => {
                eprintln!("invalid action id: {id}");
                return Ok(());
            }
        };
        match client
            .call(
                API_ID_EXECUTE_ACTION,
                format!(r#"{{"action_id":{action_id}}}"#),
            )
            .await
        {
            Ok(_) => {
                if action_id != 99 {
                    println!(
                        "Action finished. If it holds the pose afterwards, send --id=99 to release the arm."
                    );
                }
            }
            Err(error) => describe_error(&error),
        }
    } else if let Some(name) = find_value(&arguments, "--name=") {
        // 非阻塞：动作在机器人后台播放，播完自动释放手臂。
        match client
            .call(
                API_ID_EXECUTE_CUSTOM_ACTION,
                format!(r#"{{"action_name":"{name}"}}"#),
            )
            .await
        {
            Ok(_) => println!("custom action started: {name}"),
            Err(error) => describe_error(&error),
        }
    } else if arguments.iter().any(|argument| argument == "--stop") {
        match client.call(API_ID_STOP_CUSTOM_ACTION, String::new()).await {
            Ok(_) => println!("custom action stopped"),
            Err(error) => describe_error(&error),
        }
    } else {
        print_usage();
    }

    client.close();
    factory.close().await
}

fn print_usage() {
    println!("Unitree R1 Arm Action Example.");
    println!("  --list          列出全部预置动作与已录制动作");
    println!("  --id=<动作编号>  执行预置动作（99 释放手臂）");
    println!("  --name=<动作名>  执行示教录制的自定义动作（大小写敏感）");
    println!("  --stop          停止正在播放的自定义动作");
    println!("示例：r1_arm_action --id=27   # 握手");
}

fn find_value<'a>(arguments: &'a [String], prefix: &str) -> Option<&'a str> {
    arguments
        .iter()
        .find_map(|argument| argument.strip_prefix(prefix))
}

/// 与上游 `ArmActionErrorDesc` 一致：把错误码翻译成可操作提示。
fn describe_error(error: &unitree_sdk2::Error) {
    match error.code() {
        ERR_COMMON => eprintln!("服务端内部错误"),
        ERR_ARMSDK_OCCUPIED => eprintln!("rt/arm_sdk 被占用，或已有动作正在执行"),
        ERR_HOLDING => eprintln!("手臂正在保持上一动作的姿态，需先发 99 或同一动作编号释放"),
        ERR_INVALID_ACTION_ID => eprintln!("动作编号无效，可用 --list 查看支持的动作"),
        ERR_LOAD_ACTION_FILE => eprintln!("动作文件加载失败，或自定义动作不存在"),
        ERR_INVALID_FSM_ID => {
            eprintln!("当前 fsm 状态不允许触发该动作，请确认机器人处于内置控制器而非调试模式")
        }
        ERR_ACTION_FILE_EXIST => eprintln!("同名自定义动作已存在"),
        ERR_LOW_BATTERY => eprintln!("电量过低，请求被拒绝"),
        ERR_MOTOR => eprintln!("存在电机报错，请求被拒绝"),
        _ => eprintln!("Request failed, error: {error}"),
    }
}
