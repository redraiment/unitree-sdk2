//! 对应 `example/helloworld/publisher.cpp`：向 `TopicHelloWorld` 每秒发布一帧文本消息。
//!
//! 上游示例为该主题自定义了 `HelloWorldData` IDL（`userID` 与 `message` 两个字段）。
//! 本仓库不引入示例专用线格式，改用 DDS 标准 `std_msgs/msg/String`，
//! 把两个字段拼成一行文本，跨语言互通时以文本内容为准。
//!
//! 运行前按 README 配置 `CYCLONEDDS_URI`，然后执行 `cargo run --bin helloworld_publish`。

use std::time::Duration;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;
use unitree_sdk2::Result;
use unitree_sdk2::protocol::idl::ros2::StringMsg;
use unitree_sdk2::transport::ChannelFactory;

const TOPIC: &str = "TopicHelloWorld";

#[tokio::main]
async fn main() -> Result<()> {
    let factory = ChannelFactory::new(0).await?;
    let publisher = factory.publisher::<StringMsg>(TOPIC).await?;

    loop {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_millis());
        let message = StringMsg {
            data: format!("userID:{now}, message:HelloWorld."),
        };
        publisher.write(message).await?;
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}
