//! 对应 `example/g1/dex3/g1_dex3_example.cpp`：Dex3 灵巧手的旋转、抓握与状态读取。
//!
//! 上游用非阻塞 `getchar` 轮询按键，这里改为“后台线程读一行、`watch` 通道通知主循环”，
//! 主循环仍按每个状态本身的节奏发布指令。
//! 指令主题是 `rt/dex3/{left,right}/cmd`，状态主题是上游示例使用的
//! `rt/lf/dex3/{left,right}/state`。
//!
//! 用法：`cargo run --features g1 --bin g1_dex3`，然后按提示输入 `L` 或 `R`；
//! 交互期间可用 `r`（旋转）、`g`（抓握）、`s`（停止）、`p`（打印状态）、`q`（退出）。

use std::io;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::watch;
use unitree_sdk2::protocol::idl::hg;
use unitree_sdk2::robot::low_level::MessagePublisher;
use unitree_sdk2::robot::low_level::StateSubscription;
use unitree_sdk2::transport::ChannelFactory;

const MOTOR_MAX: usize = 7;
/// 左手的 URDF 限位。
const MAX_LIMITS_LEFT: [f32; MOTOR_MAX] = [1.05, 1.05, 1.75, 0.0, 0.0, 0.0, 0.0];
const MIN_LIMITS_LEFT: [f32; MOTOR_MAX] = [-1.05, -0.724, 0.0, -1.57, -1.75, -1.57, -1.75];
/// 右手的 URDF 限位。
const MAX_LIMITS_RIGHT: [f32; MOTOR_MAX] = [1.05, 0.742, 0.0, 1.57, 1.75, 1.57, 1.75];
const MIN_LIMITS_RIGHT: [f32; MOTOR_MAX] = [-1.05, -1.05, -1.75, 0.0, 0.0, 0.0, 0.0];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum State {
    Init,
    Rotate,
    Grip,
    Stop,
    Print,
}

impl State {
    fn name(self) -> &'static str {
        match self {
            Self::Init => "INIT",
            Self::Rotate => "ROTATE",
            Self::Grip => "GRIP",
            Self::Stop => "STOP",
            Self::Print => "PRINT",
        }
    }
}

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    println!(" --- Unitree Robotics --- ");
    println!("     Dex3 Hand Example      ");

    println!("Please input the hand id (L for left hand, R for right hand): ");
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    let input = input.trim().to_owned();

    let (command_topic, state_topic, max_limits, min_limits) = match input.as_str() {
        "L" => (
            "rt/dex3/left/cmd",
            "rt/lf/dex3/left/state",
            MAX_LIMITS_LEFT,
            MIN_LIMITS_LEFT,
        ),
        "R" => (
            "rt/dex3/right/cmd",
            "rt/lf/dex3/right/state",
            MAX_LIMITS_RIGHT,
            MIN_LIMITS_RIGHT,
        ),
        _ => {
            println!("Invalid hand id. Please input 'L' or 'R'.");
            return Ok(());
        }
    };

    let factory = ChannelFactory::new(0).await?;

    let command = hg::HandCmd {
        motor_cmd: vec![hg::MotorCmd::default(); MOTOR_MAX],
        ..Default::default()
    };
    let mut publisher = MessagePublisher::new(&factory, command_topic, command).await?;
    let hand_state =
        StateSubscription::new(&factory, state_topic, hg::HandState::default()).await?;

    let (state_sender, mut state_receiver) = watch::channel(State::Init);
    let init_transition = state_sender.clone();
    spawn_input_monitor(Arc::new(state_sender));

    let mut last_state = State::Init;
    // 旋转模式的振荡计数与方向，与上游的 `_count`/`dir` 对应。
    let mut count = 1_i32;
    let mut direction = 1_i32;

    loop {
        let state = *state_receiver.borrow_and_update();
        if state != last_state {
            println!("\n--- Current State: {} ---", state.name());
            println!(
                "Commands:\n  r - Rotate\n  g - Grip\n  p - Print_state\n  q - Quit\n  s - Stop"
            );
            last_state = state;
        }

        match state {
            State::Init => {
                println!("Initializing...");
                // 与上游一致：初始化后立刻转入旋转。
                let _ = init_transition.send(State::Rotate);
            }
            State::Rotate => {
                for index in 0..MOTOR_MAX {
                    let middle = (max_limits[index] + min_limits[index]) / 2.0;
                    let amplitude = (max_limits[index] - min_limits[index]) / 2.0;
                    let command = &mut publisher.message.motor_cmd[index];
                    command.mode = mode_byte(index, 0x01, false);
                    command.tau = 0.0;
                    command.kp = 0.5;
                    command.kd = 0.1;
                    command.q =
                        middle + amplitude * (count as f32 / 20000.0 * std::f32::consts::PI).sin();
                }
                publisher.publish().await?;
                count += direction;
                if count >= 10000 {
                    direction = -1;
                }
                if count <= -10000 {
                    direction = 1;
                }
                tokio::time::sleep(Duration::from_micros(100)).await;
            }
            State::Grip => {
                for index in 0..MOTOR_MAX {
                    let middle = (max_limits[index] + min_limits[index]) / 2.0;
                    let command = &mut publisher.message.motor_cmd[index];
                    command.mode = mode_byte(index, 0x01, false);
                    command.tau = 0.0;
                    command.q = middle;
                    command.dq = 0.0;
                    command.kp = 1.5;
                    command.kd = 0.1;
                }
                publisher.publish().await?;
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
            State::Stop => {
                for (index, command) in publisher.message.motor_cmd.iter_mut().enumerate() {
                    command.mode = mode_byte(index, 0x01, true);
                    command.tau = 0.0;
                    command.dq = 0.0;
                    command.kp = 0.0;
                    command.kd = 0.0;
                    command.q = 0.0;
                }
                publisher.publish().await?;
                tokio::time::sleep(Duration::from_secs(1)).await;
                break;
            }
            State::Print => {
                // 还没收到过状态时跳过打印，避免误读全零快照。
                if hand_state.last_update_time().is_some() {
                    let state_message = hand_state.message();
                    let mut values = Vec::with_capacity(MOTOR_MAX);
                    for index in 0..MOTOR_MAX {
                        let range = max_limits[index] - min_limits[index];
                        let normalized =
                            (state_message.motor_state[index].q - min_limits[index]) / range;
                        values.push(normalized.clamp(0.0, 1.0));
                    }
                    // 清屏 + 回到左上角，与上游的 ANSI 序列一致。
                    print!("\u{1b}[2J\u{1b}[H");
                    println!("-- Hand State --");
                    println!("--- Current State: {} ---", state.name());
                    println!("Commands:\n  r - Rotate\n  g - Grip\n  t - Test\n  q - Quit");
                    println!(" {input}: {values:?}");
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        }
    }

    publisher.close().await?;
    hand_state.close().await?;
    factory.close().await?;
    Ok(())
}

/// `RIS_Mode_t` 的位域打包：低 4 位是电机编号，第 4～6 位是状态，最高位是超时标志。
fn mode_byte(index: usize, status: u8, timeout: bool) -> u8 {
    ((index as u8) & 0x0F) | ((status & 0x07) << 4) | (u8::from(timeout) << 7)
}

fn spawn_input_monitor(sender: Arc<watch::Sender<State>>) {
    std::thread::spawn(move || {
        let mut line = String::new();
        loop {
            line.clear();
            if io::stdin().read_line(&mut line).is_err() {
                return;
            }
            match line.trim() {
                "q" => {
                    println!("Exiting...");
                    let _ = sender.send(State::Stop);
                    return;
                }
                "r" => {
                    let _ = sender.send(State::Rotate);
                }
                "g" => {
                    let _ = sender.send(State::Grip);
                }
                "p" => {
                    let _ = sender.send(State::Print);
                }
                "s" => {
                    let _ = sender.send(State::Stop);
                }
                _ => {}
            }
        }
    });
}
