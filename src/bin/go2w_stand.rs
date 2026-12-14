//! 对应 `example/go2w/go2w_stand_example.cpp`：轮式 Go2-W 的底层站立动作。
//!
//! 与 `go2_stand` 的流程一致，差异全部来自上游示例：
//! 刚度提高到 70、第三段放慢到 2000 周期，并在第三段用 ±3 rad/s 的
//! 速度指令让 4 个轮毂电机先正转、再反转、最后停转。
//!
//! ⚠️ 运行前请确保机器人被吊起或平放在地面。
//! 用法：`cargo run --features go2w --bin go2w_stand`

use std::io;
use std::time::Duration;
use unitree_sdk2::protocol::idl::go2::LowCmd;
use unitree_sdk2::protocol::idl::go2::LowState;
use unitree_sdk2::robot::go2::low_level::low_cmd_publisher;
use unitree_sdk2::robot::go2::low_level::low_state_subscription;
use unitree_sdk2::robot::go2::motion_switcher::MotionSwitcherClient;
use unitree_sdk2::transport::ChannelFactory;

const LEG_JOINTS: usize = 12;
const WHEEL_JOINTS: std::ops::Range<usize> = 12..16;
const KP: f32 = 70.0;
const KD: f32 = 5.0;
const WARMUP_TICKS: u32 = 500;

const TARGET_1: [f32; LEG_JOINTS] = [
    0.0, 1.36, -2.65, 0.0, 1.36, -2.65, -0.2, 1.36, -2.65, 0.2, 1.36, -2.65,
];
const TARGET_2: [f32; LEG_JOINTS] = [
    0.0, 0.67, -1.3, 0.0, 0.67, -1.3, 0.0, 0.67, -1.3, 0.0, 0.67, -1.3,
];
const TARGET_3: [f32; LEG_JOINTS] = [
    -0.35, 1.36, -2.65, 0.35, 1.36, -2.65, -0.5, 1.36, -2.65, 0.5, 1.36, -2.65,
];

struct Sequence {
    start: [f32; LEG_JOINTS],
    captured: bool,
    ticks: u32,
    percent: [f32; 4],
    durations: [f32; 4],
}

impl Sequence {
    fn new() -> Self {
        Self {
            start: [0.0; LEG_JOINTS],
            captured: false,
            ticks: 0,
            percent: [0.0; 4],
            durations: [500.0, 500.0, 2000.0, 900.0],
        }
    }

    fn step(&mut self, state: &LowState) -> [f32; LEG_JOINTS] {
        self.ticks += 1;
        if self.ticks < WARMUP_TICKS {
            return [0.0; LEG_JOINTS];
        }
        if !self.captured {
            for (index, slot) in self.start.iter_mut().enumerate() {
                *slot = state.motor_state[index].q;
            }
            self.captured = true;
        }

        if self.percent[0] < 1.0 {
            self.percent[0] = (self.percent[0] + 1.0 / self.durations[0]).min(1.0);
            return lerp(&self.start, &TARGET_1, self.percent[0]);
        }
        if self.percent[1] < 1.0 {
            self.percent[1] = (self.percent[1] + 1.0 / self.durations[1]).min(1.0);
            return lerp(&TARGET_1, &TARGET_2, self.percent[1]);
        }
        if self.percent[2] < 1.0 {
            self.percent[2] = (self.percent[2] + 1.0 / self.durations[2]).min(1.0);
            return TARGET_2;
        }
        if self.percent[3] < 1.0 {
            self.percent[3] = (self.percent[3] + 1.0 / self.durations[3]).min(1.0);
            return lerp(&TARGET_2, &TARGET_3, self.percent[3]);
        }
        TARGET_3
    }

    /// 第三段按进度切换轮毂速度：正转 0.4、反转 0.4、停转。
    fn wheel_speed(&self) -> Option<f32> {
        if self.percent[2] <= 0.0 || self.percent[2] >= 1.0 {
            return None;
        }
        Some(if self.percent[2] < 0.4 {
            3.0
        } else if self.percent[2] < 0.8 {
            -3.0
        } else {
            0.0
        })
    }

    fn finished(&self) -> bool {
        self.percent[3] >= 1.0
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
        if let Some(speed) = sequence.wheel_speed() {
            apply_wheels(&mut publisher.message, speed);
        }
        publisher.publish().await?;

        if sequence.finished() && !done {
            println!("The example is done!");
            done = true;
        }
    }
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

/// 轮毂电机只给速度与阻尼，位置刚度必须为零。
fn apply_wheels(command: &mut LowCmd, speed: f32) {
    for index in WHEEL_JOINTS {
        let motor = &mut command.motor_cmd[index];
        motor.q = 0.0;
        motor.dq = speed;
        motor.kp = 0.0;
        motor.kd = KD;
        motor.tau = 0.0;
    }
}
