//! 对应 `example/go2/high_level/go2_utlidar_switch.py`：切换激光雷达开关。
//!
//! Python 示例先开、再关，并用 500 ms 间隔重复发送以保证下发成功；
//! 这里用命令行参数选择目标状态，默认 `OFF`，与示例终态一致。
//!
//! 用法：`cargo run --features go2 --bin go2_utlidar_switch -- [ON|OFF]`

use std::env;
use std::time::Duration;
use unitree_sdk2::Result;
use unitree_sdk2::protocol::idl::ros2::StringMsg;
use unitree_sdk2::transport::ChannelFactory;

const TOPIC: &str = "rt/utlidar/switch";

#[tokio::main]
async fn main() -> Result<()> {
    let switch = match env::args().nth(1).as_deref() {
        Some("ON") | Some("on") => "ON",
        _ => "OFF",
    };

    let factory = ChannelFactory::new(0).await?;
    let publisher = factory.publisher::<StringMsg>(TOPIC).await?;
    // 与 Python 的 500 ms 重发一致，连续发送若干帧后再释放通道。
    for _ in 0..4 {
        publisher
            .write(StringMsg {
                data: switch.to_owned(),
            })
            .await?;
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    println!("utlidar switch set to {switch}");

    factory.close().await
}
