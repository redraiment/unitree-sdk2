//! G1D/H2D 底盘正弦联动的共用实现，对应 `g1_agv_client_example.cpp` 与
//! `h2d_agv_client_example.cpp`（两者逐字节相同）。
//!
//! 40 步为一个周期，速度与高度共用同一个正弦相位，每 50 ms 分别下发 `Move`
//! 与 `HeightAdjust`。

#![allow(dead_code)]

use std::f32::consts::PI;
use std::time::Duration;
use unitree_sdk2::Result;
use unitree_sdk2::robot::g1::agv::AgvClient;
use unitree_sdk2::transport::ChannelFactory;

const CYCLE_PERIOD: f32 = 40.0;
const VX_AMPLITUDE: f32 = 0.3;
const VYAW_AMPLITUDE: f32 = 0.3;
const HEIGHT_AMPLITUDE: f32 = 1.0;

pub async fn run(factory: &ChannelFactory) -> Result<()> {
    let client = AgvClient::connect(factory).await?;
    client.transport().set_timeout(Duration::from_secs(3));

    let mut cycle_count = 0_u32;
    loop {
        let phase = (cycle_count as f32 % CYCLE_PERIOD) / CYCLE_PERIOD * 2.0 * PI;

        let vx = VX_AMPLITUDE * phase.sin();
        let vyaw = VYAW_AMPLITUDE * phase.sin();
        match client.r#move(vx, 0.0, vyaw).await {
            Ok(()) => println!("Call Move vx:{vx} vyaw:{vyaw} ret:0"),
            Err(error) => println!("Call Move vx:{vx} vyaw:{vyaw} ret:{}", error.code()),
        }
        tokio::time::sleep(Duration::from_millis(50)).await;

        let height = HEIGHT_AMPLITUDE * phase.sin();
        match client.height_adjust(height).await {
            Ok(()) => println!("Call HeightAdjust height:{height} ret:0"),
            Err(error) => println!("Call HeightAdjust height:{height} ret:{}", error.code()),
        }

        cycle_count = cycle_count.wrapping_add(1);
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}
