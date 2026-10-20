//! Device-specific low-level DDS helpers.
//!
//! Publishers prepare checksums and controller fields before asynchronous
//! writes. Subscriptions retain the latest sample and expose connection and
//! joystick timeouts. Receiving a message does not silently discard it on CRC
//! mismatch; call the message's `verify_crc` when validation is required.

use crate::channel::{ChannelFactory, ChannelPublisher, Subscription};
use crate::utils::joystick::Joystick;
use crate::{Error, Result};
use cyclonedds::DdsType;
use std::time::{Duration, Instant, SystemTime};
use tokio::sync::watch;

#[cfg(feature = "g1")]
pub mod g1;
#[cfg(feature = "go2")]
pub mod go2;
#[cfg(feature = "r1")]
pub mod r1;
#[cfg(any(feature = "g1", feature = "h2"))]
pub mod terminations;

/// An owned command buffer and asynchronous publisher. Mutable access ensures
/// preparation and publication cannot race with edits to the command.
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

    /// Customize a topic and its pre-publication preparation.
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

    /// Prepare a sample and allow time for a subscriber to match before writing.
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

/// Background subscription with an owned snapshot of the latest message.
/// Cloning a snapshot never retains a lock across an `.await` point.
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

    /// Await a snapshot newer than the last version observed by this receiver.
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

    /// Wait for a fresh sample, then allow the upstream 100 ms stabilization
    /// interval. The future can be bounded with `tokio::time::timeout`.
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

/// A decoded joystick and the upstream 3-second all-zero-packet timeout.
///
/// This flag is updated only when [`Self::update`] is called. It follows C++'s
/// wall-clock time and examines the supplied packet, even if it is an older
/// snapshot. Use [`StateSubscription::is_timeout`] separately to detect a lost
/// DDS connection. Button and axis timing uses a monotonic clock.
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
            // A clock adjustment into the past produces negative elapsed time
            // in C++; it neither sets nor clears an existing timeout flag.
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
impl StateSubscription<crate::idl::go2::LowState> {
    /// Update filtered joystick state from the most recent snapshot, matching
    /// the explicit `update` call made by the C++ convenience subscription.
    pub fn update_joystick(&mut self) {
        let packet = self.state.borrow().0.wireless_remote;
        self.remote.update(&packet);
    }
}

#[cfg(any(feature = "g1", feature = "h1", feature = "h2", feature = "r1"))]
impl StateSubscription<crate::idl::hg::LowState> {
    pub fn update_joystick(&mut self) {
        let packet = self.state.borrow().0.wireless_remote;
        self.remote.update(&packet);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::joystick::RemoteData;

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
        // C++ treats a repeatedly processed nonzero snapshot as active even
        // when DDS has not received a fresh message. Connection timeout is
        // independent and must be checked separately by the caller.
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
