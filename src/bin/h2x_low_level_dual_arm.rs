//! 对应 `example/h2x/low_level/h2x_dual_arm_example.cpp`：H2X 原速回放双臂轨迹。
//!
//! 轨迹回放实现见 `shared/dual_arm.rs`：先归零 3 秒，再按 500 Hz 回放 15～28 号手臂关节。
//! 运行前请把机器人悬挂固定，并确认运动服务已释放占用。
//!
//! 用法：`cargo run --features h2x --bin h2x_low_level_dual_arm -- [--seq <motion.seq 路径>]`
//! 默认读取 `providers/unitree_sdk2/example/h2x/low_level/behavior_lib/motion.seq`。

use std::env;
use unitree_sdk2::Result;
use unitree_sdk2::transport::ChannelFactory;

#[path = "shared/dual_arm.rs"]
mod dual_arm;

const HG_JOINTS: [usize; 31] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
    26, 27, 28, 29, 30,
];

const KP: [f32; 31] = [
    150.0, 160.0, 160.0, 250.0, 90.0, 60.0, 150.0, 160.0, 160.0, 250.0, 90.0, 60.0, 300.0, 400.0,
    1000.0, 90.0, 55.0, 20.0, 55.0, 20.0, 10.0, 10.0, 90.0, 55.0, 20.0, 55.0, 20.0, 10.0, 10.0,
    60.0, 60.0,
];

const KD: [f32; 31] = [
    2.0, 2.0, 2.0, 2.0, 0.1, 0.3, 2.0, 2.0, 2.0, 2.0, 0.1, 0.3, 10.0, 20.0, 50.0, 2.0, 1.0, 0.4,
    1.0, 0.3, 0.3, 0.3, 2.0, 1.0, 0.4, 1.0, 0.3, 0.3, 0.3, 2.0, 2.0,
];

const DEFAULT_SEQ: &str = "providers/unitree_sdk2/example/h2x/low_level/behavior_lib/motion.seq";

#[tokio::main]
async fn main() -> Result<()> {
    let seq_path = find_option("--seq").unwrap_or_else(|| DEFAULT_SEQ.to_owned());
    let factory = ChannelFactory::new(0).await?;
    let spec = dual_arm::Spec {
        hg_joints: &HG_JOINTS,
        kp: &KP,
        kd: &KD,
        first_arm_joint: 15,
        last_arm_joint: 28,
        speed_scale: 1.0,
    };
    dual_arm::run(&factory, &spec, &seq_path).await?;
    factory.close().await
}

fn find_option(name: &str) -> Option<String> {
    let mut arguments = env::args().skip(1);
    while let Some(argument) = arguments.next() {
        if argument == name {
            return arguments.next();
        }
        if let Some(value) = argument.strip_prefix(&format!("{name}=")) {
            return Some(value.to_owned());
        }
    }
    None
}
