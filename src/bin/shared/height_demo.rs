//! G1D/H2D 升降柱 PD 位置控制的共用实现，对应 `g1d_height_control.cpp` 与
//! `h2d_height_control.cpp`。
//!
//! 高度反馈来自 `rt/hispeed_state`（`geometry_msgs::Point32`，`y` 分量即柱高），
//! 控制量是 `HeightAdjust` 的垂直速度 vz；连续 20 个周期进入 1 mm 容差后
//! 发送 0 速度收尾，高度数据超过 500 ms 未更新即视为超时并停止。

#![allow(dead_code)]

use std::time::Duration;
use std::time::Instant;
use unitree_sdk2::Result;
use unitree_sdk2::protocol::idl::ros2;
use unitree_sdk2::robot::g1::agv::AgvClient;
use unitree_sdk2::robot::low_level::StateSubscription;
use unitree_sdk2::transport::ChannelFactory;

const STATE_TOPIC: &str = "rt/hispeed_state";
const KP: f32 = 20.0;
const KD: f32 = 0.3;
const MAX_VZ: f32 = 0.8;
const ARRIVE_TOLERANCE: f32 = 0.001;
const ARRIVE_STABLE_CYCLES: u32 = 20;
const CONTROL_PERIOD: Duration = Duration::from_millis(50);
const HEIGHT_TIMEOUT: Duration = Duration::from_millis(500);

pub async fn run(factory: &ChannelFactory, target: f32, label: &str) -> Result<()> {
    let client = AgvClient::connect(factory).await?;
    client.transport().set_timeout(Duration::from_secs(3));

    let mut state = StateSubscription::new(factory, STATE_TOPIC, ros2::Point32::default()).await?;
    state.set_timeout(HEIGHT_TIMEOUT);
    println!("Subscribe topic: {STATE_TOPIC}");
    println!("Waiting for height data...");
    state.wait_for_connection().await?;

    // PD 控制：上一次误差用于差分项。
    let mut previous_error = target - state.message().y;
    let mut previous_time = Instant::now();
    let mut arrive_count = 0_u32;

    loop {
        if state.is_timeout() {
            let _ = client.height_adjust(0.0).await;
            println!("\n[ERROR] Height data timeout.");
            return Ok(());
        }

        let now = Instant::now();
        let mut dt = now.duration_since(previous_time).as_secs_f32();
        if dt <= 0.0 {
            dt = CONTROL_PERIOD.as_secs_f32();
        }
        previous_time = now;
        let height = state.message().y;
        let error = target - height;
        let derivative = (error - previous_error) / dt;
        previous_error = error;

        let mut vz = (KP * error + KD * derivative).clamp(-MAX_VZ, MAX_VZ);
        if error.abs() <= ARRIVE_TOLERANCE {
            vz = 0.0;
            arrive_count += 1;
        } else {
            arrive_count = 0;
        }

        if let Err(failure) = client.height_adjust(vz).await {
            let _ = client.height_adjust(0.0).await;
            println!("\n[ERROR] HeightAdjust failed, ret: {}", failure.code());
            return Ok(());
        }
        print!(
            "\r{label} column height: {height:.4} m | target: {target:.4} m | error: {error:.4} m | vz: {vz:.4}    "
        );

        if arrive_count >= ARRIVE_STABLE_CYCLES {
            let _ = client.height_adjust(0.0).await;
            println!("\nTarget height reached: {target:.4} m");
            return Ok(());
        }

        tokio::time::sleep(CONTROL_PERIOD).await;
    }
}
