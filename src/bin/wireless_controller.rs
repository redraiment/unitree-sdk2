//! 对应 `example/wireless_controller/main.cpp`：订阅无线遥控器原始状态并打印按键。
//!
//! 上游通过 `advanced_gamepad.hpp` 做死区与平滑滤波；Rust 侧使用
//! [`unitree_sdk2::protocol::remote::Joystick`]，滤波参数与 C++ 手柄解码一致。
//! 与上游一样只读取手柄，不向下发任何运动指令。
//!
//! 用法：`cargo run --features go2 --bin wireless_controller`

use std::time::Duration;
use unitree_sdk2::Result;
use unitree_sdk2::protocol::idl::go2::WirelessController;
use unitree_sdk2::protocol::remote::Joystick;
use unitree_sdk2::protocol::remote::RemoteData;
use unitree_sdk2::transport::ChannelFactory;

const TOPIC: &str = "rt/wirelesscontroller";

#[tokio::main]
async fn main() -> Result<()> {
    let factory = ChannelFactory::new(0).await?;
    let subscriber = factory.subscriber::<WirelessController>(TOPIC).await?;

    // 上游示例设置 smooth = 0.2、dead_zone = 0.5。
    let mut joystick = Joystick::default();
    joystick.lx.smooth = 0.2;
    joystick.ly.smooth = 0.2;
    joystick.rx.smooth = 0.2;
    joystick.ry.smooth = 0.2;
    joystick.lx.deadzone = 0.5;
    joystick.ly.deadzone = 0.5;
    joystick.rx.deadzone = 0.5;
    joystick.ry.deadzone = 0.5;
    let mut press_count = 0;

    loop {
        let message = subscriber.recv().await?;
        // 复用 40 字节线格式解码，使按键位与摇杆语义和机器人固件一致。
        let packet = RemoteData {
            header: [0xfe, 0xef],
            buttons: message.keys,
            lx: message.lx,
            rx: message.rx,
            ry: message.ry,
            ly: message.ly,
            ..RemoteData::default()
        }
        .to_bytes();
        joystick.extract(&packet);
        if joystick.a.state.on_pressed {
            press_count += 1;
        }

        println!("lx: {}", joystick.lx.data);
        println!(
            "A: pressed: {}, on_press: {}, on_release: {}",
            joystick.a.state.pressed, joystick.a.state.on_pressed, joystick.a.state.on_released
        );
        println!("press count: {press_count}");
        println!("===========================");
        tokio::time::sleep(Duration::from_millis(40)).await;
    }
}
