//! 连接 G1 运动服务并读取 FSM 状态。

use std::time::Duration;
use unitree_sdk2::robot::g1::loco::LocoClient;
use unitree_sdk2::transport::ChannelFactory;

#[tokio::main]
async fn main() -> unitree_sdk2::Result<()> {
    let factory = ChannelFactory::new(0).await?;
    let client = LocoClient::connect(&factory).await?;
    client.transport().set_timeout(Duration::from_secs(2));
    println!("fsm_id = {}", client.get_fsm_id().await?);
    factory.close().await
}
