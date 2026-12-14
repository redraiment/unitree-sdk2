//! 对应 `example/obstacles_avoid/obstacles_avoid_move.py`：打开避障后走一段再停下。
//!
//! 顺序：反复打开避障开关直到确认生效 → 允许 API 遥控 → 以 0.5 m/s 前进 1 秒
//! → 停住 → 关闭 API 遥控 → 下发绝对/增量零位姿。中断时同样先停车再关遥控。
//!
//! 用法：`cargo run --features go2 --bin go2_obstacles_avoid_move`

use std::time::Duration;
use unitree_sdk2::Result;
use unitree_sdk2::robot::go2::obstacles_avoid::ObstaclesAvoidClient;
use unitree_sdk2::transport::ChannelFactory;

#[tokio::main]
async fn main() -> Result<()> {
    let factory = ChannelFactory::new(0).await?;
    let client = ObstaclesAvoidClient::connect(&factory).await?;
    client.transport().set_timeout(Duration::from_secs(3));

    while !client.switch_get().await? {
        client.switch_set(true).await?;
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    println!("obstacles avoid switch on");

    client.use_remote_command_from_api(true).await?;
    tokio::time::sleep(Duration::from_millis(500)).await;

    client.r#move(0.5, 0.0, 0.0).await?;
    tokio::time::sleep(Duration::from_secs(1)).await;
    client.r#move(0.0, 0.0, 0.0).await?;
    client.use_remote_command_from_api(false).await?;
    tokio::time::sleep(Duration::from_secs(1)).await;

    client.move_to_absolute_position(0.0, 0.0, 0.0).await?;
    client.move_to_increment_position(0.0, 0.0, 0.0).await?;

    factory.close().await
}
