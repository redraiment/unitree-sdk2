//! 对应 `example/motionSwitcher/motion_switcher_example.py`：查询运动服务并选择模式。
//!
//! Python 示例在循环中查询当前模式，命名匹配的运动服务则先释放再按名称选中；
//! 无法直接选中时退回 `release_mode`。Rust 侧逻辑一致。
//!
//! 运动服务是跨机型共享实现，本示例以 Go2 暴露的入口演示；
//! 其他机型换成对应模块的同名客户端即可。
//!
//! 用法：`cargo run --features go2 --bin motion_switcher`

use std::time::Duration;
use unitree_sdk2::Result;
use unitree_sdk2::robot::go2::motion_switcher::MotionSwitcherClient;
use unitree_sdk2::transport::ChannelFactory;

#[tokio::main]
async fn main() -> Result<()> {
    let factory = ChannelFactory::new(0).await?;
    let client = MotionSwitcherClient::connect(&factory).await?;
    client.transport().set_timeout(Duration::from_secs(3));

    loop {
        let mode = client.check_mode().await?;
        println!("mode: name: {}, form: {}", mode.name, mode.form);

        let result = client.select_mode(&mode.name).await;
        match result {
            Ok(()) => println!("select mode success"),
            Err(error) => {
                println!("select mode failed: {error}");
                match client.release_mode().await {
                    Ok(()) => println!("release mode success"),
                    Err(error) => println!("release mode failed: {error}"),
                }
            }
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}
