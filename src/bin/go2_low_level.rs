//! 对应 `example/go2/go2_low_level.cpp`：底层正弦摆动单关节示例。
//!
//! 上游按 2 ms 周期发布 `rt/lowcmd`：先把 3 个前腿关节从实测位置插值到正弦中心，
//! 再让关节 1、2 按 1 Hz 正弦摆动。示例只改写关节 2，其余关节保持初始指令。
//!
//! ⚠️ 运行前请确保机器人被吊起，并已释放运动服务。
//! 用法：`cargo run --features go2 --bin go2_low_level`

use std::f32::consts::PI;
use std::time::Duration;
use unitree_sdk2::Result;
use unitree_sdk2::protocol::idl::go2::LowState;
use unitree_sdk2::robot::go2::low_level::low_cmd_publisher;
use unitree_sdk2::robot::go2::low_level::low_state_subscription;
use unitree_sdk2::transport::ChannelFactory;

const POS_STOP_F: f32 = 2.146E+9;
const VEL_STOP_F: f32 = 16000.0;
const CONTROL_DT: f32 = 0.002;
const SIN_MID_Q: [f32; 3] = [0.0, 1.2, -2.0];
const FREQ_HZ: f32 = 1.0;

/// 上游前 400 个周期把关节插值到正弦中心，之后进入稳态正弦。
struct SineCommand {
    init: [f32; 3],
    desired: [f32; 3],
    ticks: u32,
    rate_count: u32,
    sin_count: u32,
    kp: [f32; 3],
    kd: [f32; 3],
}

impl SineCommand {
    fn new() -> Self {
        Self {
            init: [0.0; 3],
            desired: [0.0; 3],
            ticks: 0,
            rate_count: 0,
            sin_count: 0,
            kp: [0.0; 3],
            kd: [0.0; 3],
        }
    }

    fn step(&mut self, state: &LowState) {
        self.ticks += 1;
        if self.ticks < 20 {
            for (index, slot) in self.init.iter_mut().enumerate() {
                *slot = state.motor_state[index].q;
            }
        }
        if (10..400).contains(&self.ticks) {
            self.rate_count += 1;
            let rate = self.rate_count as f32 / 200.0;
            self.kp = [5.0; 3];
            self.kd = [1.0; 3];
            for index in 0..3 {
                self.desired[index] = self.init[index] * (1.0 - rate) + SIN_MID_Q[index] * rate;
            }
        }
        if self.ticks >= 400 {
            self.sin_count += 1;
            let time = CONTROL_DT * self.sin_count as f32;
            let phase = time * (FREQ_HZ * 2.0 * PI);
            self.desired[0] = SIN_MID_Q[0];
            self.desired[1] = SIN_MID_Q[1] + 0.6 * phase.sin();
            self.desired[2] = SIN_MID_Q[2] - 0.9 * phase.sin();
        }
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let factory = ChannelFactory::new(0).await?;
    let mut publisher = low_cmd_publisher(&factory).await?;
    let mut state = low_state_subscription(&factory).await?;
    state.wait_for_connection().await?;

    // 与上游 InitLowCmd 一致：全部关节先进入柔性停止状态。
    for motor in &mut publisher.message.motor_cmd {
        motor.q = POS_STOP_F;
        motor.dq = VEL_STOP_F;
        motor.kp = 0.0;
        motor.kd = 0.0;
        motor.tau = 0.0;
    }

    let mut command = SineCommand::new();
    loop {
        tokio::time::sleep(Duration::from_millis(2)).await;
        command.step(&state.message());

        // 上游只对关节 2 写入正弦目标。
        let motor = &mut publisher.message.motor_cmd[2];
        motor.q = command.desired[2];
        motor.dq = 0.0;
        motor.kp = command.kp[2];
        motor.kd = command.kd[2];
        motor.tau = 0.0;
        publisher.publish().await?;
    }
}
