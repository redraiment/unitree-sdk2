//! 对应 `example/go2/go2_stand_example.cpp`：底层站立动作示例。
//!
//! 流程与上游一致：先释放运动服务，再以 2 ms 周期发布 `rt/lowcmd`，
//! 依次完成“记录起始关节 → 抬腿收拢 → 降低重心 → 双腿分开”。
//! CRC 由 [`unitree_sdk2::robot::go2::low_level::low_cmd_publisher`] 在写入前补齐。
//!
//! ⚠️ 运行前请确保机器人被吊起或平放在地面。
//! 用法：`cargo run --features go2 --bin go2_stand`

use std::io;
use std::time::Duration;
use unitree_sdk2::protocol::idl::go2::LowCmd;
use unitree_sdk2::protocol::idl::go2::LowState;
use unitree_sdk2::robot::go2::low_level::low_cmd_publisher;
use unitree_sdk2::robot::go2::low_level::low_state_subscription;
use unitree_sdk2::robot::go2::motion_switcher::MotionSwitcherClient;
use unitree_sdk2::transport::ChannelFactory;

const LEG_JOINTS: usize = 12;
const KP: f32 = 60.0;
const KD: f32 = 5.0;
/// 上游以 500 个控制周期（1 秒）等待底层状态稳定后再开始动作。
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

/// 四段插值进度，单位与上游相同：每周期增加 `1 / duration`。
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
            durations: [500.0, 500.0, 1000.0, 900.0],
        }
    }

    /// 推进一次并返回当前 12 个关节的期望位置。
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

    fn done(&self) -> bool {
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

    // 释放运动控制服务，否则底层指令会被高级运动服务覆盖。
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
    println!("The example is started. Press Ctrl+C to exit.");

    loop {
        tokio::time::sleep(Duration::from_millis(2)).await;
        let low_state = state.message();
        if !low_state.verify_crc() {
            eprintln!("[ERROR] CRC Error");
        }

        let targets = sequence.step(&low_state);
        apply_legs(&mut publisher.message, &targets);
        publisher.publish().await?;

        if sequence.ticks == WARMUP_TICKS + 1 {
            print_sensor_summary(&low_state);
        }
        if sequence.done() && sequence.ticks == WARMUP_TICKS + 1000 {
            println!("The example is done! Keep publishing to hold the posture.");
        }
    }
}

/// 只覆盖前 12 个腿部关节，其余关节保持发布器默认值。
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

/// 与上游一致地读取一帧传感器数据，用于确认底层状态可用。
fn print_sensor_summary(state: &LowState) {
    println!("Read sensor data example: ");
    println!("Joint 0 pos: {}", state.motor_state[0].q);
    println!(
        "Imu accelerometer : x: {} y: {} z: {}",
        state.imu_state.accelerometer[0],
        state.imu_state.accelerometer[1],
        state.imu_state.accelerometer[2]
    );
    println!("Foot force {}", state.foot_force[0]);
    println!();
}
