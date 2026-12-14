//! 对应 `example/h2x/low_level/terminations.cpp`：实时检查运行时的终止条件。
//!
//! 触发时会打印对应条件名，用于在真机上逐项验证（倾倒、断网、过速、过热等）。
//!
//! 用法：`cargo run --features h2x --bin h2x_low_level_terminations`

use unitree_sdk2::Result;
use unitree_sdk2::transport::ChannelFactory;

#[path = "shared/terminations.rs"]
mod terminations_check;

#[tokio::main]
async fn main() -> Result<()> {
    let factory = ChannelFactory::new(0).await?;
    terminations_check::run(&factory).await?;
    factory.close().await
}
