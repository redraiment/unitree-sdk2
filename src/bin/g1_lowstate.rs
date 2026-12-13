//! 订阅 G1 的 `rt/lowstate` 并打印首帧摘要。
//!
//! 运行前把 `CYCLONEDDS_URI` 指向机器人所在网卡，或使用回环配置做连通性验证。

use unitree_sdk2::robot::g1::low_level::low_state_subscription;
use unitree_sdk2::transport::ChannelFactory;

#[tokio::main]
async fn main() -> unitree_sdk2::Result<()> {
    let factory = ChannelFactory::new(0).await?;
    let mut subscription = low_state_subscription(&factory).await?;
    let state = subscription.changed().await?;
    println!("mode_machine = {}", state.mode_machine);
    println!("crc_valid = {}", state.verify_crc());
    subscription.close().await?;
    factory.close().await
}
