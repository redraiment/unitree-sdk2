//! 各设备专用的底层 DDS 辅助功能。
//!
//! 发布器在异步写入前准备校验和及控制器字段。
//! 订阅保留最新样本，并提供连接超时和手柄超时状态。
//! 接收消息时不会因 CRC 不匹配而静默丢弃；
//! 需要验证时，请调用消息的 `verify_crc`。

use crate::Error;
use crate::Result;
use crate::protocol::remote::Joystick;
use crate::transport::ChannelFactory;
use crate::transport::ChannelPublisher;
use crate::transport::DdsType;
use crate::transport::Subscription;
use std::time::Duration;
use std::time::Instant;
use std::time::SystemTime;
use tokio::sync::watch;

#[cfg(any(feature = "g1", feature = "h2"))]
pub mod terminations;

/// 持有所有权的指令缓冲区和异步发布器。可变访问保证
/// 准备和发布过程不会与指令编辑发生竞争。
pub struct MessagePublisher<T: DdsType> {
    pub message: T,
    pub joystick: Option<Joystick>,
    channel: ChannelPublisher<T>,
    prepare: fn(&mut T, Option<&Joystick>),
}

impl<T: DdsType + Clone + Sync> MessagePublisher<T> {
    pub async fn new(factory: &ChannelFactory, topic: &str, message: T) -> Result<Self> {
        Self::with_prepare(factory, topic, message, |_, _| {}).await
    }

    /// 自定义主题及发布前的准备操作。
    pub async fn with_prepare(
        factory: &ChannelFactory,
        topic: &str,
        message: T,
        prepare: fn(&mut T, Option<&Joystick>),
    ) -> Result<Self> {
        Ok(Self {
            message,
            joystick: None,
            channel: factory.publisher(topic).await?,
            prepare,
        })
    }

    pub fn topic(&self) -> &str {
        self.channel.topic()
    }

    pub fn matched_readers(&self) -> u32 {
        self.channel.matched_readers()
    }

    /// 准备样本，并在写入前为订阅者匹配预留时间。
    pub async fn publish_with_wait(&mut self, wait: Duration) -> Result<()> {
        (self.prepare)(&mut self.message, self.joystick.as_ref());
        self.channel
            .write_with_wait(self.message.clone(), wait)
            .await
    }

    pub async fn publish(&mut self) -> Result<()> {
        (self.prepare)(&mut self.message, self.joystick.as_ref());
        self.channel.write(self.message.clone()).await
    }

    pub async fn close(self) -> Result<()> {
        self.channel.close().await
    }
}

/// 后台订阅，持有最新消息快照的所有权。
/// 克隆快照不会跨 `.await` 点持有锁。
pub struct StateSubscription<T: DdsType> {
    channel: Subscription,
    state: watch::Receiver<(T, Option<Instant>)>,
    timeout: Duration,
    topic: String,
    pub remote: RemoteTracker,
}

impl<T: DdsType + Clone + Sync> StateSubscription<T> {
    pub async fn new(factory: &ChannelFactory, topic: &str, initial: T) -> Result<Self> {
        let (updates, state) = watch::channel((initial, None));
        let channel = factory
            .subscribe(topic, 0, move |sample| {
                updates.send_replace((sample, Some(Instant::now())));
                std::future::ready(())
            })
            .await?;
        Ok(Self {
            channel,
            state,
            timeout: Duration::from_secs(1),
            topic: topic.to_owned(),
            remote: RemoteTracker::default(),
        })
    }

    pub fn message(&self) -> T {
        self.state.borrow().0.clone()
    }

    pub fn topic(&self) -> &str {
        &self.topic
    }

    /// 等待比此接收器上次观测版本更新的快照。
    pub async fn changed(&mut self) -> Result<T> {
        self.state.changed().await.map_err(|_| Error::Closed)?;
        Ok(self.state.borrow_and_update().0.clone())
    }

    pub fn last_update_time(&self) -> Option<Instant> {
        self.state.borrow().1
    }

    pub fn set_timeout(&mut self, timeout: Duration) {
        self.timeout = timeout;
    }

    pub fn is_timeout(&self) -> bool {
        expired(self.last_update_time(), Instant::now(), self.timeout)
    }

    /// 等待新样本，然后等待上游规定的 100 毫秒稳定期。
    /// 可通过 `tokio::time::timeout` 限制此 future 的等待时间。
    pub async fn wait_for_connection(&mut self) -> Result<()> {
        while self.is_timeout() {
            self.state.changed().await.map_err(|_| Error::Closed)?;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
        Ok(())
    }

    pub async fn close(self) -> Result<()> {
        self.channel.close().await
    }
}

fn expired(last: Option<Instant>, now: Instant, timeout: Duration) -> bool {
    last.is_none_or(|last| now.saturating_duration_since(last) > timeout)
}

/// 解码后的手柄及上游规定的全零数据包三秒超时状态。
///
/// 此标志仅在调用 [`Self::update`] 时更新。它遵循 C++ 的系统时钟行为，
/// 检查传入的数据包，即使该数据包是较旧的快照。
/// 应单独使用 [`StateSubscription::is_timeout`] 检测 DDS 连接丢失。
/// 按钮和摇杆轴的计时使用单调时钟。
#[derive(Clone, Debug)]
pub struct RemoteTracker {
    pub joystick: Joystick,
    last_active: SystemTime,
    timed_out: bool,
}

impl Default for RemoteTracker {
    fn default() -> Self {
        Self {
            joystick: Joystick::default(),
            last_active: SystemTime::UNIX_EPOCH,
            timed_out: false,
        }
    }
}

impl RemoteTracker {
    pub fn update(&mut self, packet: &[u8; 40]) {
        self.update_with_clocks(packet, SystemTime::now(), Instant::now());
    }

    fn update_with_clocks(
        &mut self,
        packet: &[u8; 40],
        wall_time: SystemTime,
        monotonic_time: Instant,
    ) {
        if packet.iter().all(|&byte| byte == 0) {
            // 时钟向过去调整会在 C++ 中产生负的经过时间；
            // 此时既不设置也不清除已有超时标志。
            if wall_time
                .duration_since(self.last_active)
                .is_ok_and(|elapsed| elapsed > Duration::from_secs(3))
            {
                self.timed_out = true;
            }
        } else {
            self.last_active = wall_time;
            self.timed_out = false;
        }
        self.joystick.extract_at(packet, monotonic_time);
    }

    pub fn is_timeout(&self) -> bool {
        self.timed_out
    }
}

#[cfg(any(
    feature = "go2",
    feature = "b2",
    feature = "h1",
    feature = "a2",
    feature = "as2",
    feature = "g1"
))]
impl StateSubscription<crate::protocol::idl::go2::LowState> {
    /// 根据最新快照更新滤波后的手柄状态，
    /// 与 C++ 便捷订阅中显式调用 `update` 的行为一致。
    pub fn update_joystick(&mut self) {
        let packet = self.state.borrow().0.wireless_remote;
        self.remote.update(&packet);
    }
}

#[cfg(any(feature = "g1", feature = "h1", feature = "h2", feature = "r1"))]
impl StateSubscription<crate::protocol::idl::hg::LowState> {
    pub fn update_joystick(&mut self) {
        let packet = self.state.borrow().0.wireless_remote;
        self.remote.update(&packet);
    }
}

#[cfg(test)]
mod tests {
    use super::RemoteTracker;
    use super::expired;
    use crate::protocol::remote::RemoteData;
    use std::time::Duration;
    use std::time::Instant;
    use std::time::SystemTime;

    #[test]
    fn remote_timeout_retains_cpp_strict_boundary() {
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
        let monotonic_time = Instant::now();
        let mut tracker = RemoteTracker::default();
        assert!(!tracker.is_timeout());
        tracker.update_with_clocks(&[0; 40], now, monotonic_time);
        assert!(tracker.is_timeout());
        let packet = RemoteData {
            buttons: 0x100,
            ..RemoteData::default()
        }
        .to_bytes();
        tracker.update_with_clocks(&packet, now, monotonic_time);
        assert!(!tracker.is_timeout());
        assert!(tracker.joystick.a.state.on_pressed);
        tracker.update_with_clocks(
            &[0; 40],
            now + Duration::from_secs(3),
            monotonic_time + Duration::from_secs(3),
        );
        assert!(!tracker.is_timeout());
        assert!(tracker.joystick.a.state.on_released);
        tracker.update_with_clocks(
            &[0; 40],
            now + Duration::from_millis(3001),
            monotonic_time + Duration::from_millis(3001),
        );
        assert!(tracker.is_timeout());
        tracker.update_with_clocks(
            &packet,
            now + Duration::from_secs(4),
            monotonic_time + Duration::from_secs(4),
        );
        assert!(!tracker.is_timeout());
    }

    #[test]
    fn remote_timeout_preserves_wall_clock_reversal_and_explicit_update_behavior() {
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
        let monotonic_time = Instant::now();
        let mut tracker = RemoteTracker::default();
        let mut packet = [0; 40];
        packet[0] = 1;
        tracker.update_with_clocks(&packet, now, monotonic_time);
        tracker.update_with_clocks(&[0; 40], now - Duration::from_secs(10), monotonic_time);
        assert!(!tracker.is_timeout());
        tracker.update_with_clocks(&[0; 40], now + Duration::from_secs(4), monotonic_time);
        assert!(tracker.is_timeout());
        tracker.update_with_clocks(&[0; 40], now - Duration::from_secs(10), monotonic_time);
        assert!(tracker.is_timeout());
        // 即使 DDS 没有收到新消息，C++ 仍将重复处理的非零快照视为活跃状态。
        // 连接超时独立判断，调用方必须另行检查。
        tracker.update_with_clocks(&packet, now + Duration::from_secs(100), monotonic_time);
        assert!(!tracker.is_timeout());
    }

    #[test]
    fn connection_timeout_has_exact_boundary_and_no_sample_is_stale() {
        let now = Instant::now();
        assert!(expired(None, now, Duration::from_secs(1)));
        assert!(!expired(
            Some(now),
            now + Duration::from_secs(1),
            Duration::from_secs(1)
        ));
        assert!(expired(
            Some(now),
            now + Duration::from_millis(1001),
            Duration::from_secs(1)
        ));
    }
}
