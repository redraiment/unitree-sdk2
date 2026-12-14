//! 对应 `example/go2/go2_vui_client.cpp` 与 `example/vui_client/vui_client_example.py`：
//! 交替设置/读取灯光亮度与音量。
//!
//! 两个上游示例覆盖同一组 VUI 接口，这里按 Python 的完整顺序执行：
//! 亮度 1~10、亮度 0、音量 1~10、音量 0，每次设置后回读一次。
//!
//! 用法：`cargo run --features go2 --bin go2_vui`

use std::time::Duration;
use unitree_sdk2::Result;
use unitree_sdk2::robot::go2::vui::VuiClient;
use unitree_sdk2::transport::ChannelFactory;

#[tokio::main]
async fn main() -> Result<()> {
    let factory = ChannelFactory::new(0).await?;
    let client = VuiClient::connect(&factory).await?;
    client.transport().set_timeout(Duration::from_secs(1));

    for level in (1..=10).chain([0]) {
        client.set_brightness(level).await?;
        let value = client.get_brightness().await?;
        println!("SetBrightness level={level}, GetBrightness value={value}");
        tokio::time::sleep(Duration::from_secs(1)).await;
    }

    for level in (1..=10).chain([0]) {
        client.set_volume(level).await?;
        let value = client.get_volume().await?;
        println!("SetVolume level={level}, GetVolume value={value}");
        tokio::time::sleep(Duration::from_secs(1)).await;
    }

    factory.close().await
}
