//! H1/H2/R1 等 `hg` 消息机型共用的低层发布/订阅构造。
//!
//! `robot::g1::low_level` 里已有同样的两个构造，但那是 G1 机型的薄壳；
//! 为了让 H1/H2/R1 示例不必额外启用 `g1` feature，这里按 `hg::LowCmd`/`hg::LowState`
//! 复刻同样的行为（主题名与 CRC 预处理一致）。

#![allow(dead_code)]

use unitree_sdk2::Result;
use unitree_sdk2::protocol::idl::hg;
use unitree_sdk2::robot::low_level::MessagePublisher;
use unitree_sdk2::robot::low_level::StateSubscription;
use unitree_sdk2::transport::ChannelFactory;

/// 发布 `rt/lowcmd`，发布前刷新 CRC。
pub async fn low_cmd_publisher(factory: &ChannelFactory) -> Result<MessagePublisher<hg::LowCmd>> {
    MessagePublisher::with_prepare(factory, "rt/lowcmd", hg::LowCmd::default(), |message, _| {
        message.update_crc()
    })
    .await
}

/// 订阅 `rt/lowstate`。
pub async fn low_state_subscription(
    factory: &ChannelFactory,
) -> Result<StateSubscription<hg::LowState>> {
    StateSubscription::new(factory, "rt/lowstate", hg::LowState::default()).await
}
