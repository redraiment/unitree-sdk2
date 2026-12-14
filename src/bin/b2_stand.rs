//! 对应 `example/b2/b2_stand_example.cpp`：B2 五段式底层站立动作。
//!
//! 与 Go2 示例相比，B2 用更高的刚度（Kp 1000 / Kd 10）和五段插值：
//! 收腿 → 降低重心 → 定高保持 → 落到半蹲 → 双腿分开。
//!
//! ⚠️ 运行前请确保机器人被吊起或平放在地面。
//! 用法：`cargo run --features b2 --bin b2_stand`

use std::io;
use std::time::Duration;
use unitree_sdk2::Result;
use unitree_sdk2::protocol::idl::go2::LowCmd;
use unitree_sdk2::protocol::idl::go2::LowState;
use unitree_sdk2::protocol::remote::Joystick;
use unitree_sdk2::robot::b2::motion_switcher::MotionSwitcherClient;
use unitree_sdk2::robot::low_level::MessagePublisher;
use unitree_sdk2::robot::low_level::StateSubscription;
use unitree_sdk2::transport::ChannelFactory;

const LEG_JOINTS: usize = 12;
const KP: f32 = 1000.0;
const KD: f32 = 10.0;
const WARMUP_TICKS: u32 = 500;

const TARGET_1: [f32; LEG_JOINTS] = [
    0.0, 1.36, -2.65, 0.0, 1.36, -2.65, 0.2, 1.36, -2.65, 0.2, 1.36, -2.65,
];
const TARGET_2: [f32; LEG_JOINTS] = [
    0.0, 0.67, -1.3, 0.0, 0.67, -1.3, 0.0, 0.67, -1.3, 0.0, 0.67, -1.3,
];
const TARGET_3: [f32; LEG_JOINTS] = [
    0.0, 1.36, -2.65, 0.0, 1.36, -2.65, 0.0, 1.36, -2.65, 0.0, 1.36, -2.65,
];
const TARGET_4: [f32; LEG_JOINTS] = [
    -0.5, 1.36, -2.65, 0.5, 1.36, -2.65, -0.5, 1.36, -2.65, 0.5, 1.36, -2.65,
];

/// 每段用“起止位置 + 周期数”描述，第 3 段起止相同即为定高保持。
struct Stage {
    from: [f32; LEG_JOINTS],
    to: [f32; LEG_JOINTS],
    duration: f32,
}

struct Sequence {
    start: [f32; LEG_JOINTS],
    captured: bool,
    ticks: u32,
    stage: usize,
    percent: f32,
}

impl Sequence {
    fn new() -> Self {
        Self {
            start: [0.0; LEG_JOINTS],
            captured: false,
            ticks: 0,
            stage: 0,
            percent: 0.0,
        }
    }

    fn stages(&self) -> [Stage; 5] {
        [
            Stage {
                from: self.start,
                to: TARGET_1,
                duration: 500.0,
            },
            Stage {
                from: TARGET_1,
                to: TARGET_2,
                duration: 900.0,
            },
            Stage {
                from: TARGET_2,
                to: TARGET_2,
                duration: 1000.0,
            },
            Stage {
                from: TARGET_2,
                to: TARGET_3,
                duration: 1100.0,
            },
            Stage {
                from: TARGET_3,
                to: TARGET_4,
                duration: 500.0,
            },
        ]
    }

    /// 返回当前周期应下发的 12 个腿部目标。
    fn step(&mut self, state: &LowState) -> [f32; LEG_JOINTS] {
        self.ticks += 1;
        let stages = self.stages();
        if self.ticks < WARMUP_TICKS {
            return [0.0; LEG_JOINTS];
        }
        if !self.captured {
            for (index, slot) in self.start.iter_mut().enumerate() {
                *slot = state.motor_state[index].q;
            }
            self.captured = true;
        }
        if self.stage >= stages.len() {
            return TARGET_4;
        }

        let stage = &stages[self.stage];
        self.percent = (self.percent + 1.0 / stage.duration).min(1.0);
        if self.percent >= 1.0 {
            // 与上游一致：进度到 1 的这一拍不再下发新目标，直接进入下一段。
            self.stage += 1;
            self.percent = 0.0;
            return stage.to;
        }
        lerp(&stage.from, &stage.to, self.percent)
    }

    fn finished(&self) -> bool {
        self.stage >= 5
    }
}

fn lerp(from: &[f32; LEG_JOINTS], to: &[f32; LEG_JOINTS], ratio: f32) -> [f32; LEG_JOINTS] {
    let mut target = [0.0; LEG_JOINTS];
    for (index, slot) in target.iter_mut().enumerate() {
        *slot = (1.0 - ratio) * from[index] + ratio * to[index];
    }
    target
}

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    println!("WARNING: Make sure the robot is hung up or lying on the ground.");
    println!("Press Enter to continue...");
    let mut line = String::new();
    io::stdin().read_line(&mut line)?;

    let factory = ChannelFactory::new(0).await?;
    let switcher = MotionSwitcherClient::connect(&factory).await?;
    switcher.transport().set_timeout(Duration::from_secs(10));
    loop {
        let mode = switcher.check_mode().await?;
        if mode.name.is_empty() {
            println!("The motion control-related service is deactivated.");
            break;
        }
        println!("Service: {} is activate", mode.name);
        match switcher.release_mode().await {
            Ok(()) => println!("ReleaseMode succeeded."),
            Err(error) => println!("ReleaseMode failed. error: {error}"),
        }
        tokio::time::sleep(Duration::from_secs(5)).await;
    }

    let mut publisher = low_cmd_publisher(&factory).await?;
    let mut state = low_state_subscription(&factory).await?;
    state.wait_for_connection().await?;
    let mut sequence = Sequence::new();
    let mut done = false;

    loop {
        tokio::time::sleep(Duration::from_millis(2)).await;
        let low_state = state.message();
        let targets = sequence.step(&low_state);
        apply_legs(&mut publisher.message, &targets);
        publisher.publish().await?;

        if sequence.finished() && !done {
            println!("The example is done!");
            done = true;
        }
    }
}

/// B2 使用与 Go2 相同的 `unitree_go` 底层消息，但便捷构造函数只挂在 Go2 机型下，
/// 这里按协议约定自行构造发布器并补齐 CRC。
async fn low_cmd_publisher(factory: &ChannelFactory) -> Result<MessagePublisher<LowCmd>> {
    let mut command = LowCmd {
        head: [0xfe, 0xef],
        level_flag: 0xff,
        ..LowCmd::default()
    };
    for motor in &mut command.motor_cmd {
        motor.mode = 1;
    }
    MessagePublisher::with_prepare(
        factory,
        "rt/lowcmd",
        command,
        |message: &mut LowCmd, _joystick: Option<&Joystick>| message.update_crc(),
    )
    .await
}

/// 订阅 `rt/lowstate`，每帧按需校验 CRC。
async fn low_state_subscription(factory: &ChannelFactory) -> Result<StateSubscription<LowState>> {
    StateSubscription::new(factory, "rt/lowstate", LowState::default()).await
}

fn apply_legs(command: &mut LowCmd, targets: &[f32; LEG_JOINTS]) {
    for (index, target) in targets.iter().enumerate() {
        let motor = &mut command.motor_cmd[index];
        motor.q = *target;
        motor.dq = 0.0;
        motor.kp = KP;
        motor.kd = KD;
        motor.tau = 0.0;
    }
}
