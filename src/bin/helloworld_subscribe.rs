//! 对应 `example/helloworld/subscriber.cpp`：订阅 `TopicHelloWorld` 并演示反复重建订阅。
//!
//! 上游在“订阅 5 秒、关闭、等待 3 秒、重新订阅”之间循环两次后常驻订阅。
//! 这里保留同一节奏，只是为了验证通道的重建行为。
//!
//! 运行前按 README 配置 `CYCLONEDDS_URI`，然后执行 `cargo run --bin helloworld_subscribe`。

use std::time::Duration;
use unitree_sdk2::Result;
use unitree_sdk2::protocol::idl::ros2::StringMsg;
use unitree_sdk2::transport::ChannelFactory;

const TOPIC: &str = "TopicHelloWorld";

#[tokio::main]
async fn main() -> Result<()> {
    let factory = ChannelFactory::new(0).await?;

    for _ in 0..2 {
        listen(&factory, Duration::from_secs(5)).await?;
        println!("reseted. sleep 3");
        tokio::time::sleep(Duration::from_secs(3)).await;
    }
    listen(&factory, Duration::from_secs(u64::MAX)).await
}

/// 在给定时长内打印收到的每一帧，超时后关闭订阅。
async fn listen(factory: &ChannelFactory, period: Duration) -> Result<()> {
    let subscriber = factory.subscriber::<StringMsg>(TOPIC).await?;
    let deadline = tokio::time::Instant::now() + period;
    loop {
        tokio::select! {
            _ = tokio::time::sleep_until(deadline) => break,
            message = subscriber.recv() => println!("{}", message?.data),
        }
    }
    subscriber.close().await
}
