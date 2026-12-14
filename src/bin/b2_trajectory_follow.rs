//! 对应 `example/go2/go2_trajectory_follow.cpp`：以 2 ms 周期持续跟踪正弦轨迹。
//!
//! 注意：上游把该示例放在 `go2/` 目录，但 Go2 的 C++ 运动客户端与 Python Go2 客户端
//! 都没有声明 `TrajectoryFollow`，该接口只存在于 B2 协议（API ID 1018）。
//! 本仓库同样只在 `robot::b2::sport` 暴露它，因此示例迁移到 B2 机型下的二进制，
//! 轨迹生成与下发节奏与上游完全一致。
//!
//! 用法：`cargo run --features b2 --bin b2_trajectory_follow`

use std::f32::consts::PI;
use std::time::Duration;
use unitree_sdk2::Result;
use unitree_sdk2::robot::b2::sport::PathPoint;
use unitree_sdk2::robot::b2::sport::SportClient;
use unitree_sdk2::transport::ChannelFactory;

const VX: f32 = 0.3;
const DELTA: f32 = 0.06;
const DT: f32 = 0.002;
const POINTS: usize = 30;

#[tokio::main]
async fn main() -> Result<()> {
    let factory = ChannelFactory::new(0).await?;
    let client = SportClient::connect(&factory).await?;
    client.transport().set_timeout(Duration::from_secs(10));

    // 上游先让机器人站起并进入平衡站立，再开始跟踪轨迹。
    client.stand_up().await?;
    client.balance_stand().await?;

    let mut count = 0.0_f32;
    let mut cycle = 0_u32;
    loop {
        count += DT;
        let mut path = Vec::with_capacity(POINTS);
        for index in 0..POINTS {
            let var = count + index as f32 * DELTA;
            let phase = PI * VX * var;
            path.push(PathPoint {
                t_from_start: index as f32 * DELTA,
                x: VX * var,
                y: 0.6 * phase.sin(),
                yaw: 2.0 * 0.6 * VX * PI * phase.cos(),
                vx: VX,
                vy: PI * VX * 0.6 * phase.cos(),
                vyaw: -PI * VX * 2.0 * 0.6 * VX * PI * phase.sin(),
            });
        }

        client.trajectory_follow(&path).await?;
        cycle += 1;
        println!("{cycle}");
        tokio::time::sleep(Duration::from_millis(2)).await;
    }
}
