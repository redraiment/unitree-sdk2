//! 对应 `example/obstacles_avoid/obstacles_avoid_switch.py`：避障开关读写往返测试。
//!
//! 按 Python 示例的节奏：读版本 → 读开关 → 开 → 读 → 关 → 读 → 恢复原状态，
//! 每步之间等待 3 秒，便于在真机上观察机器人避障行为。
//!
//! 用法：`cargo run --features go2 --bin go2_obstacles_avoid_switch`

use std::time::Duration;
use unitree_sdk2::Result;
use unitree_sdk2::robot::go2::obstacles_avoid::ObstaclesAvoidClient;
use unitree_sdk2::transport::ChannelFactory;

#[tokio::main]
async fn main() -> Result<()> {
    let factory = ChannelFactory::new(0).await?;
    let client = ObstaclesAvoidClient::connect(&factory).await?;
    client.transport().set_timeout(Duration::from_secs(3));

    println!(
        "server api version: {}",
        client.transport().server_api_version().await?
    );

    let original = client.switch_get().await?;
    println!("switch get success. enable: {original}");
    tokio::time::sleep(Duration::from_secs(3)).await;

    for enable in [true, false] {
        client.switch_set(enable).await?;
        println!("switch set success. enable: {enable}");
        tokio::time::sleep(Duration::from_secs(3)).await;
        let current = client.switch_get().await?;
        println!("switch get success. enable: {current}");
        tokio::time::sleep(Duration::from_secs(3)).await;
    }

    // 恢复到示例开始前的状态，避免把机器人留在关闭避障的配置。
    client.switch_set(original).await?;
    println!("restore switch. enable: {original}");

    factory.close().await
}
