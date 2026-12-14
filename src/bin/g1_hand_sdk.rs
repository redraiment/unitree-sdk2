//! 对应 `example/g1/high_level/g1_hand_sdk_example.cpp`：通过 `rt/hand_sdk` 直接驱动 4 个手部电机。
//!
//! 权重以 `cmds[0].mode = weight * 100` 编码，实际力矩为
//! `weight * Hand_SDK + (1 - weight) * G1_Cmd`；本例取全权重，每秒在 +0.3 / -0.3
//! 之间切换力矩，让手在“握紧”和“张开”之间往复。
//!
//! 用法：`cargo run --features g1 --bin g1_hand_sdk`（Ctrl-C 退出）

use unitree_sdk2::Result;
use unitree_sdk2::protocol::idl::go2;
use unitree_sdk2::robot::low_level::MessagePublisher;
use unitree_sdk2::transport::ChannelFactory;

const MOTOR_NUM: usize = 4;

#[tokio::main]
async fn main() -> Result<()> {
    let factory = ChannelFactory::new(0).await?;

    let mut message = go2::MotorCmds {
        cmds: vec![go2::MotorCmd::default(); MOTOR_NUM],
    };
    // 权重 1.0 表示完全由本进程控制手部。
    message.cmds[0].mode = 100;

    let mut publisher = MessagePublisher::new(&factory, "rt/hand_sdk", message).await?;

    let mut tau = 0.3_f32;
    loop {
        tau = -tau;
        for command in &mut publisher.message.cmds {
            command.tau = tau;
        }
        publisher.publish().await?;
        println!("hand tau = {tau}");
        tokio::time::sleep(std::time::Duration::from_secs(1)).await;
    }
}
