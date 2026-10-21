//! Asynchronous DDS channels for Unitree topics.
//!
//! Entity creation, history-cache drains, writes, and deletion run on Tokio's
//! blocking pool. Native listeners track arrival and wake a Tokio task; user
//! callbacks never run on a CycloneDDS receive thread. Close resources before
//! shutting down the runtime when deterministic DDS teardown is required.

mod arrival;

#[cfg(test)]
mod async_tests;

use crate::dds::{
    DataReader, DataWriter, DdsType, DomainParticipant, Listener, Publisher, Qos, Subscriber,
};
use crate::utils::queue::BoundedQueue;
use crate::{Error, Result};
use arrival::ArrivalTracker;
use std::{
    collections::VecDeque,
    future::Future,
    ops::Deref,
    pin::Pin,
    sync::{
        Arc, OnceLock, Weak,
        atomic::{AtomicU32, AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};
use tokio::{
    runtime::Handle,
    sync::{Mutex, Notify, OwnedMutexGuard, watch},
    task::JoinHandle,
};

pub const CHANNEL_PREFIX: &str = "rt/api/";
pub const REQUEST_SUFFIX: &str = "/request";
pub const RESPONSE_SUFFIX: &str = "/response";

pub fn request_topic(service: &str) -> String {
    format!("{CHANNEL_PREFIX}{service}{REQUEST_SUFFIX}")
}
pub fn response_topic(service: &str) -> String {
    format!("{CHANNEL_PREFIX}{service}{RESPONSE_SUFFIX}")
}

/// Native QoS policies. Missing policies retain the CycloneDDS defaults used by
/// the upstream factory. Builders are supplied by [`crate::dds::Qos`].
#[derive(Clone, Default)]
pub struct ChannelQos {
    pub participant: Option<Qos>,
    pub publisher: Option<Qos>,
    pub subscriber: Option<Qos>,
    pub topic: Option<Qos>,
    pub writer: Option<Qos>,
    pub reader: Option<Qos>,
}

// Native entity destruction may join network threads. Capture the runtime when
// creating an entity so its destructor never joins those threads on a worker.
struct DeferredDrop<T: Send + 'static> {
    value: Option<T>,
    runtime: Handle,
}
impl<T: Send + 'static> DeferredDrop<T> {
    fn new(value: T, runtime: Handle) -> Self {
        Self {
            value: Some(value),
            runtime,
        }
    }
    fn destroy(mut self) {
        drop(self.value.take());
    }
}
impl<T: Send + 'static> Deref for DeferredDrop<T> {
    type Target = T;
    fn deref(&self) -> &T {
        self.value.as_ref().expect("live DDS resource")
    }
}
impl<T: Send + 'static> Drop for DeferredDrop<T> {
    fn drop(&mut self) {
        if let Some(value) = self.value.take() {
            self.runtime.spawn_blocking(move || drop(value));
        }
    }
}
async fn release<T: Send + Sync + 'static>(resource: Arc<DeferredDrop<T>>) -> Result<()> {
    tokio::task::spawn_blocking(move || {
        // Other users (including in-flight writes) retain their own reference.
        if let Ok(resource) = Arc::try_unwrap(resource) {
            resource.destroy();
        }
    })
    .await?;
    Ok(())
}

struct FactoryEntities {
    publisher: Publisher,
    subscriber: Subscriber,
    participant: DomainParticipant,
    qos: ChannelQos,
}

/// An explicitly owned participant. Clone this factory to share its DDS domain.
#[derive(Clone)]
pub struct ChannelFactory {
    entities: Arc<DeferredDrop<FactoryEntities>>,
    domain_id: u32,
}
impl ChannelFactory {
    /// Create a participant using the process's startup DDS configuration.
    ///
    /// Set `CYCLONEDDS_URI` before launching the application to select network
    /// interfaces. CycloneDDS reads it when first creating the selected domain;
    /// participants in an existing domain reuse that domain's configuration.
    /// If unset, CycloneDDS uses its default network selection. This constructor
    /// does not modify the environment or reconfigure an existing domain.
    pub async fn new(domain_id: u32) -> Result<Self> {
        Self::with_qos(domain_id, ChannelQos::default()).await
    }

    /// Select a network interface at startup, then asynchronously create a participant.
    ///
    /// The interface is an OS interface name (for example, `eth0`), not an IP
    /// address. Invalid names (empty, blank, control characters, or invalid XML
    /// characters) produce [`Error::InvalidParameter`] without changing the
    /// environment. Whether the interface exists is checked by CycloneDDS when
    /// the returned future is polled.
    ///
    /// # Startup requirement
    ///
    /// **Call only during single-threaded process startup, before creating a
    /// Tokio runtime, DDS entities, or any other threads.** This ordinary `fn`
    /// sets `CYCLONEDDS_URI` immediately; only DDS creation is deferred to the
    /// returned future. Do not call it inside `#[tokio::main]`.
    ///
    /// Although this interface does not require an `unsafe` block from its
    /// caller, it wraps [`std::env::set_var`]. On Unix, concurrent environment
    /// access from other threads (including native libraries and implicit reads
    /// such as DNS resolution) can cause undefined behavior. The SDK cannot
    /// enforce this process-wide precondition; an SDK mutex would not protect
    /// accesses made outside the SDK.
    ///
    /// # Configuration scope
    ///
    /// Replaces the entire existing `CYCLONEDDS_URI` with XML for `domain_id`;
    /// it does not merge settings. The change affects this process and children
    /// subsequently inheriting its environment, not its parent shell or system
    /// settings. Dropping the future, failed initialization, and closing the
    /// factory do not restore the old value. Keep the configuration unchanged
    /// until initialization finishes. Existing DDS domains retain their prior
    /// configuration. For multiple domains with different settings, supply a
    /// combined startup XML and use [`Self::new`] instead.
    ///
    /// See the crate's startup example for calling this before building Tokio.
    pub fn with_interface(
        domain_id: u32,
        network_interface: &str,
    ) -> impl Future<Output = Result<Self>> + Send + 'static + use<> {
        let configured = interface_config(domain_id, network_interface).map(|xml| {
            // The documented single-threaded startup restriction is required
            // for set_var on Unix. It is a caller obligation, not a guarantee
            // established by this wrapper. Do not move this into the future:
            // polling normally happens after Tokio has started its threads.
            unsafe { std::env::set_var("CYCLONEDDS_URI", xml) };
        });
        async move {
            configured?;
            Self::new(domain_id).await
        }
    }

    /// Apply participant and endpoint QoS policies. Network configuration still
    /// comes from `CYCLONEDDS_URI`, as described in [`Self::new`].
    pub async fn with_qos(domain_id: u32, qos: ChannelQos) -> Result<Self> {
        let runtime = Handle::current();
        let entities = tokio::task::spawn_blocking(move || -> Result<_> {
            let participant = DomainParticipant::with_qos(domain_id, qos.participant.as_ref())?;
            let publisher = Publisher::with_qos(&participant, qos.publisher.as_ref())?;
            let subscriber = Subscriber::with_qos(&participant, qos.subscriber.as_ref())?;
            Ok(Arc::new(DeferredDrop::new(
                FactoryEntities {
                    publisher,
                    subscriber,
                    participant,
                    qos,
                },
                runtime,
            )))
        })
        .await??;
        Ok(Self {
            entities,
            domain_id,
        })
    }

    pub fn domain_id(&self) -> u32 {
        self.domain_id
    }

    pub async fn publisher<T: DdsType + Sync>(&self, topic: &str) -> Result<ChannelPublisher<T>> {
        validate_topic(topic)?;
        let name = topic.to_owned();
        let factory = self.entities.clone();
        let matched = Arc::new(AtomicU32::new(0));
        let listeners_matched = matched.clone();
        let runtime = Handle::current();
        let resource = tokio::task::spawn_blocking(move || -> Result<_> {
            let topic = match factory.qos.topic.as_ref() {
                Some(qos) => factory.participant.create_topic_with_qos::<T>(&name, qos)?,
                None => factory.participant.create_topic::<T>(&name)?,
            };
            let listener = Listener::builder()
                .on_publication_matched(move |_, status| {
                    listeners_matched.store(status.current_count, Ordering::Relaxed);
                })
                .build()?;
            let writer = DataWriter::with_qos_and_listener(
                &factory.publisher,
                &topic,
                factory.qos.writer.as_ref(),
                Some(&listener),
            )?;
            Ok(Arc::new(DeferredDrop::new(
                WriterEntities {
                    writer,
                    _factory: factory,
                },
                runtime,
            )))
        })
        .await??;
        // DdsTopicChannel::SetWriter allows discovery 100 ms before returning.
        tokio::time::sleep(Duration::from_millis(100)).await;
        Ok(ChannelPublisher {
            resource,
            matched,
            topic: topic.to_owned(),
        })
    }

    pub async fn subscriber<T: DdsType + Sync>(&self, topic: &str) -> Result<ChannelSubscriber<T>> {
        validate_topic(topic)?;
        let name = topic.to_owned();
        let factory = self.entities.clone();
        let available = Arc::new(Notify::new());
        let notify = available.clone();
        let (last_received, _) = watch::channel(None);
        let tracker = ArrivalTracker::new(last_received.clone());
        let listener_resource = Arc::new(OnceLock::<Weak<DeferredDrop<ReaderEntities<T>>>>::new());
        let listener_reader = listener_resource.clone();
        let (candidate, initial_arrival) = watch::channel(None);
        let runtime = Handle::current();
        let resource = tokio::task::spawn_blocking(move || -> Result<_> {
            let topic = match factory.qos.topic.as_ref() {
                Some(qos) => factory.participant.create_topic_with_qos::<T>(&name, qos)?,
                None => factory.participant.create_topic::<T>(&name)?,
            };
            let listener = Listener::builder()
                .on_data_available(move |_| {
                    // Record arrival on the DDS receive thread, not when a
                    // delayed application eventually drains its history cache.
                    let arrival = Instant::now();
                    candidate.send_replace(Some(arrival));
                    // A weak reference avoids a reader -> listener -> reader
                    // ownership cycle. Reading marks samples as observed, so
                    // a later cache drain cannot refresh their arrival time.
                    if let Some(resource) = listener_reader.get().and_then(Weak::upgrade) {
                        let _ = resource.arrival.observe(&resource.reader, arrival);
                    }
                    notify.notify_one();
                })
                .build()?;
            let reader = DataReader::with_qos_and_listener(
                &factory.subscriber,
                &topic,
                factory.qos.reader.as_ref(),
                Some(&listener),
            )?;
            let resource = Arc::new(DeferredDrop::new(
                ReaderEntities {
                    reader,
                    arrival: tracker,
                    _factory: factory,
                },
                runtime,
            ));
            // Only this constructor sets the link. Transient-local data can
            // trigger the listener before create_reader has returned.
            let _ = listener_resource.set(Arc::downgrade(&resource));
            let initial = *initial_arrival.borrow();
            if let Some(arrival) = initial {
                resource.arrival.observe(&resource.reader, arrival)?;
            }
            Ok(resource)
        })
        .await??;
        Ok(ChannelSubscriber {
            resource,
            available,
            pending: Arc::new(Mutex::new(VecDeque::new())),
            last_received,
            topic: topic.to_owned(),
        })
    }

    /// Run an asynchronous callback. A nonzero capacity uses the C++ SDK's
    /// oldest-message eviction policy when the callback cannot keep up.
    pub async fn subscribe<T, F, Fut>(
        &self,
        topic: &str,
        capacity: usize,
        mut callback: F,
    ) -> Result<Subscription>
    where
        T: DdsType + Sync,
        F: FnMut(T) -> Fut + Send + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        let subscriber = self.subscriber::<T>(topic).await?;
        let last_received = subscriber.last_received.subscribe();
        let evicted = Arc::new(AtomicU64::new(0));
        // Retain the reader until close has joined the subscription tasks and
        // waited for any uncancellable native cache drain to finish.
        let cleanup = Some(Box::pin(release_reader(
            subscriber.resource.clone(),
            subscriber.pending.clone(),
        )) as Cleanup);
        let (shutdown, mut stop_reader) = watch::channel(false);
        let stop_reader_on_exit = StopOnDrop(shutdown.clone());
        if capacity == 0 {
            let reader = tokio::spawn(async move {
                let _stop_on_exit = stop_reader_on_exit;
                loop {
                    let sample = tokio::select! {
                        biased;
                        _ = stop_reader.changed() => return Ok(()),
                        sample = subscriber.recv() => sample?,
                    };
                    callback(sample).await;
                }
            });
            Ok(Subscription {
                reader: Some(reader),
                callback: None,
                last_received,
                evicted,
                shutdown,
                cleanup,
            })
        } else {
            let queue = Arc::new(BoundedQueue::new(capacity));
            let input = queue.clone();
            let drops = evicted.clone();
            let mut stop_callback = shutdown.subscribe();
            let stop_callback_on_exit = StopOnDrop(shutdown.clone());
            let reader = tokio::spawn(async move {
                let _stop_on_exit = stop_reader_on_exit;
                loop {
                    let sample = tokio::select! {
                        biased;
                        _ = stop_reader.changed() => return Ok(()),
                        sample = subscriber.recv() => sample?,
                    };
                    if !input.put(sample, true, false).await {
                        drops.fetch_add(1, Ordering::Relaxed);
                    }
                }
            });
            let callback = tokio::spawn(async move {
                let _stop_on_exit = stop_callback_on_exit;
                loop {
                    let sample = tokio::select! {
                        biased;
                        _ = stop_callback.changed() => break,
                        sample = queue.get(None) => sample,
                    };
                    if let Some(sample) = sample {
                        tokio::select! {
                            biased;
                            _ = stop_callback.changed() => break,
                            _ = callback(sample) => {},
                        }
                    }
                }
            });
            Ok(Subscription {
                reader: Some(reader),
                callback: Some(callback),
                last_received,
                evicted,
                shutdown,
                cleanup,
            })
        }
    }

    pub async fn close(self) -> Result<()> {
        release(self.entities).await
    }
}

struct WriterEntities<T: DdsType> {
    writer: DataWriter<T>,
    _factory: Arc<DeferredDrop<FactoryEntities>>,
}
pub struct ChannelPublisher<T: DdsType> {
    resource: Arc<DeferredDrop<WriterEntities<T>>>,
    matched: Arc<AtomicU32>,
    topic: String,
}
impl<T: DdsType> Clone for ChannelPublisher<T> {
    fn clone(&self) -> Self {
        Self {
            resource: self.resource.clone(),
            matched: self.matched.clone(),
            topic: self.topic.clone(),
        }
    }
}
impl<T: DdsType + Sync> ChannelPublisher<T> {
    pub fn topic(&self) -> &str {
        &self.topic
    }
    pub fn matched_readers(&self) -> u32 {
        self.matched.load(Ordering::Relaxed)
    }
    pub async fn write(&self, message: T) -> Result<()> {
        let resource = self.resource.clone();
        tokio::task::spawn_blocking(move || resource.writer.write(&message)).await??;
        Ok(())
    }
    /// Match the C++ writer's discovery grace period: wait for half the supplied
    /// duration, capped at one second, in 10 ms slices. It still writes if no
    /// reader is matched at the end; this argument is not a write deadline.
    pub async fn write_with_wait(&self, message: T, wait: Duration) -> Result<()> {
        let mut remaining = reader_wait_budget(wait);
        while !remaining.is_zero() && self.matched_readers() == 0 {
            tokio::time::sleep(Duration::from_millis(10)).await;
            remaining = remaining.saturating_sub(Duration::from_millis(10));
        }
        self.write(message).await
    }
    pub async fn close(self) -> Result<()> {
        release(self.resource).await
    }
}
fn reader_wait_budget(wait: Duration) -> Duration {
    // Upstream receives an integer count of microseconds before halving it.
    // Keeping a fractional microsecond would add an extra 10 ms sleep slice
    // at boundaries such as a requested wait of 20,001 microseconds.
    let micros = wait.as_micros();
    if micros < 10_000 {
        Duration::ZERO
    } else {
        Duration::from_micros((micros / 2).min(1_000_000) as u64)
    }
}

struct ReaderEntities<T: DdsType> {
    reader: DataReader<T>,
    arrival: ArrivalTracker,
    _factory: Arc<DeferredDrop<FactoryEntities>>,
}

async fn release_reader<T: DdsType + Sync>(
    resource: Arc<DeferredDrop<ReaderEntities<T>>>,
    pending: Arc<Mutex<VecDeque<T>>>,
) -> Result<()> {
    // A cancelled receive may still have a native take on the blocking pool.
    // Its owned buffer guard is released only after that operation finishes.
    let _pending = pending.lock().await;
    release(resource).await
}

async fn buffer_samples<T: Send + 'static>(
    mut pending: OwnedMutexGuard<VecDeque<T>>,
    take: impl FnOnce() -> Result<Vec<T>> + Send + 'static,
) -> Result<OwnedMutexGuard<VecDeque<T>>> {
    tokio::task::spawn_blocking(move || {
        pending.extend(take()?);
        Ok(pending)
    })
    .await?
}

pub struct ChannelSubscriber<T: DdsType> {
    resource: Arc<DeferredDrop<ReaderEntities<T>>>,
    available: Arc<Notify>,
    pending: Arc<Mutex<VecDeque<T>>>,
    last_received: watch::Sender<Option<Instant>>,
    topic: String,
}
impl<T: DdsType + Sync> ChannelSubscriber<T> {
    pub fn topic(&self) -> &str {
        &self.topic
    }
    pub fn last_data_available_time(&self) -> Option<Instant> {
        *self.last_received.borrow()
    }

    /// Receive the next valid sample. Concurrent receivers are serialized; a
    /// cancelled receive leaves buffered messages available to the next caller.
    pub async fn recv(&self) -> Result<T> {
        let mut pending = self.pending.clone().lock_owned().await;
        loop {
            if let Some(sample) = pending.pop_front() {
                return Ok(sample);
            }
            let notified = self.available.notified();
            tokio::pin!(notified);
            notified.as_mut().enable();
            let resource = self.resource.clone();
            // Native observations and takes share a short lock. Keep both it
            // and native sample conversion off Tokio's asynchronous workers.
            // Moving the owned buffer guard into the job also preserves data
            // if this receive is cancelled after the native take has begun.
            pending = buffer_samples(pending, move || {
                Ok(resource.arrival.take(&resource.reader)?)
            })
            .await?;
            if !pending.is_empty() {
                continue;
            }
            notified.await;
        }
    }
    pub async fn close(self) -> Result<()> {
        release_reader(self.resource, self.pending).await
    }
}

type Cleanup = Pin<Box<dyn Future<Output = Result<()>> + Send>>;

struct StopOnDrop(watch::Sender<bool>);
impl Drop for StopOnDrop {
    fn drop(&mut self) {
        self.0.send_replace(true);
    }
}

/// Owns a callback subscription and cancels it on drop.
pub struct Subscription {
    reader: Option<JoinHandle<Result<()>>>,
    callback: Option<JoinHandle<()>>,
    last_received: watch::Receiver<Option<Instant>>,
    evicted: Arc<AtomicU64>,
    shutdown: watch::Sender<bool>,
    cleanup: Option<Cleanup>,
}
impl Subscription {
    pub fn last_data_available_time(&self) -> Option<Instant> {
        *self.last_received.borrow()
    }
    pub fn evicted_messages(&self) -> u64 {
        self.evicted.load(Ordering::Relaxed)
    }
    pub fn is_finished(&self) -> bool {
        self.reader.as_ref().is_none_or(JoinHandle::is_finished)
            || self.callback.as_ref().is_some_and(JoinHandle::is_finished)
    }
    pub async fn close(mut self) -> Result<()> {
        self.shutdown.send_replace(true);
        if let Some(reader) = &self.reader {
            reader.abort();
        }
        if let Some(callback) = &self.callback {
            callback.abort();
        }
        let mut failure = None;
        if let Some(reader) = self.reader.take() {
            reader.abort();
            match reader.await {
                Ok(Err(error)) => failure = Some(error),
                Ok(Ok(())) => {}
                Err(error) if error.is_cancelled() => {}
                Err(error) => failure = Some(error.into()),
            }
        }
        if let Some(callback) = self.callback.take() {
            callback.abort();
            match callback.await {
                Ok(()) => {}
                Err(error) if error.is_cancelled() => {}
                Err(error) => {
                    failure.get_or_insert_with(|| error.into());
                }
            }
        }
        if let Some(cleanup) = self.cleanup.take() {
            failure = failure.or(cleanup.await.err());
        }
        failure.map_or(Ok(()), Err)
    }
}
impl Drop for Subscription {
    fn drop(&mut self) {
        self.shutdown.send_replace(true);
        if let Some(task) = &self.reader {
            task.abort();
        }
        if let Some(task) = &self.callback {
            task.abort();
        }
    }
}

fn interface_config(domain_id: u32, network_interface: &str) -> Result<String> {
    if network_interface.trim().is_empty()
        || network_interface
            .chars()
            .any(|c| c.is_control() || matches!(c, '\u{fffe}' | '\u{ffff}'))
    {
        return Err(Error::InvalidParameter(
            "network interface must be nonblank and contain no control or invalid XML characters"
                .into(),
        ));
    }
    let mut escaped = String::with_capacity(network_interface.len());
    for character in network_interface.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&apos;"),
            _ => escaped.push(character),
        }
    }
    Ok(format!(
        "<CycloneDDS><Domain Id=\"{domain_id}\"><General><Interfaces>\
         <NetworkInterface name=\"{escaped}\"/>\
         </Interfaces></General></Domain></CycloneDDS>"
    ))
}

fn validate_topic(topic: &str) -> Result<()> {
    if topic.is_empty() || topic.contains('\0') {
        return Err(Error::InvalidParameter(
            "topic must be nonempty and contain no NUL bytes".into(),
        ));
    }
    Ok(())
}

#[cfg(test)]
pub(crate) mod test_support {
    use super::{ChannelFactory, ChannelQos};

    const LOOPBACK_XML: &str = include_str!("../config/cyclonedds-loopback.xml");

    fn is_loopback_config(value: Option<&str>) -> bool {
        value.is_some_and(|xml| xml.trim() == LOOPBACK_XML.trim())
    }

    pub(crate) async fn factory(domain_id: u32, qos: ChannelQos) -> ChannelFactory {
        // Check before native creation: these tests must never fall back to
        // automatic interface selection. The test launcher sets the environment
        // before the process starts; no test changes global environment state.
        let config = std::env::var("CYCLONEDDS_URI").ok();
        assert!(
            is_loopback_config(config.as_deref()),
            "DDS tests require the loopback XML in CYCLONEDDS_URI; run sh scripts/check.sh or follow the README test commands"
        );
        ChannelFactory::with_qos(domain_id, qos).await.unwrap()
    }

    #[test]
    fn native_tests_require_the_exact_loopback_configuration() {
        assert!(is_loopback_config(Some(LOOPBACK_XML)));
        assert!(is_loopback_config(Some(LOOPBACK_XML.trim())));
        assert!(!is_loopback_config(None));
        assert!(!is_loopback_config(Some("")));
        assert!(!is_loopback_config(Some("<CycloneDDS/>")));
        assert!(!is_loopback_config(Some(
            &LOOPBACK_XML.replace("127.0.0.1", "192.168.123.10")
        )));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interface_configuration_selects_the_requested_domain_and_name() {
        assert_eq!(
            interface_config(42, "eth0").unwrap(),
            "<CycloneDDS><Domain Id=\"42\"><General><Interfaces>\
             <NetworkInterface name=\"eth0\"/>\
             </Interfaces></General></Domain></CycloneDDS>"
        );
        assert!(
            interface_config(0, "以太网 2")
                .unwrap()
                .contains("name=\"以太网 2\"")
        );
    }

    #[test]
    fn interface_configuration_escapes_xml_attribute_injection() {
        let xml = interface_config(0, "en<&>\"'0").unwrap();
        assert!(xml.contains("name=\"en&lt;&amp;&gt;&quot;&apos;0\""));
        let injected = interface_config(0, "\"/><NetworkInterface name=\"other").unwrap();
        assert_eq!(injected.matches("<NetworkInterface ").count(), 1);
    }

    #[test]
    fn interface_configuration_rejects_empty_and_invalid_names() {
        for name in [
            "",
            "  ",
            "\t",
            "eth\0",
            "eth\n0",
            "eth\r0",
            "eth\u{7f}",
            "\u{fffe}",
            "\u{ffff}",
        ] {
            assert!(matches!(
                interface_config(0, name),
                Err(Error::InvalidParameter(_))
            ));
        }
    }

    async fn test_factory(index: u32) -> ChannelFactory {
        test_factory_with_qos(index, ChannelQos::default()).await
    }

    async fn test_factory_with_qos(index: u32, qos: ChannelQos) -> ChannelFactory {
        let domain = 110 + std::process::id() % 10 + index * 10;
        test_support::factory(domain, qos).await
    }

    async fn native_round_trip<T>(factory: &ChannelFactory, suffix: &str, value: T) -> T
    where
        T: DdsType + Sync + Clone + PartialEq + std::fmt::Debug,
    {
        let topic = format!("unitree_rust_native_{suffix}_{}", std::process::id());
        let subscriber = factory.subscriber::<T>(&topic).await.unwrap();
        let publisher = factory.publisher::<T>(&topic).await.unwrap();
        publisher
            .write_with_wait(value.clone(), Duration::from_secs(2))
            .await
            .unwrap();
        let received = tokio::time::timeout(Duration::from_secs(5), subscriber.recv())
            .await
            .unwrap()
            .unwrap();
        publisher.close().await.unwrap();
        subscriber.close().await.unwrap();
        // Comparison happens after returning the DDS loan and deleting both
        // endpoints, so strings and sequences must own their decoded storage.
        assert_eq!(received, value);
        received
    }

    #[test]
    fn topic_names_match_upstream() {
        assert_eq!(request_topic("sport"), "rt/api/sport/request");
        assert_eq!(response_topic("sport"), "rt/api/sport/response");
        assert!(validate_topic("").is_err());
        assert!(validate_topic("rt/lowcmd\0").is_err());
    }
    #[test]
    fn discovery_budget_matches_cpp_and_not_python() {
        assert_eq!(
            reader_wait_budget(Duration::from_micros(9999)),
            Duration::ZERO
        );
        assert_eq!(
            reader_wait_budget(Duration::from_millis(10)),
            Duration::from_millis(5)
        );
        assert_eq!(
            reader_wait_budget(Duration::from_millis(100)),
            Duration::from_millis(50)
        );
        assert_eq!(
            reader_wait_budget(Duration::from_secs(10)),
            Duration::from_secs(1)
        );
        assert_eq!(
            reader_wait_budget(Duration::from_micros(20_001)),
            Duration::from_millis(10)
        );
        assert_eq!(
            reader_wait_budget(Duration::from_nanos(20_001_999)),
            Duration::from_millis(10)
        );
    }

    #[tokio::test]
    async fn cancelled_receive_keeps_samples_taken_by_an_in_flight_job() {
        let pending = Arc::new(Mutex::new(VecDeque::new()));
        let guard = pending.clone().lock_owned().await;
        let entered = Arc::new(Notify::new());
        let started = entered.clone();
        let (resume, paused) = std::sync::mpsc::channel();
        let receiver = tokio::spawn(buffer_samples(guard, move || {
            started.notify_one();
            paused.recv_timeout(Duration::from_secs(5)).unwrap();
            Ok(vec![42])
        }));
        tokio::time::timeout(Duration::from_secs(5), entered.notified())
            .await
            .unwrap();
        receiver.abort();
        assert!(receiver.await.unwrap_err().is_cancelled());
        resume.send(()).unwrap();
        let mut retained = tokio::time::timeout(Duration::from_secs(5), pending.lock())
            .await
            .unwrap();
        assert_eq!(retained.pop_front(), Some(42));
    }

    #[tokio::test]
    async fn subscription_close_joins_callback_even_when_reader_failed() {
        let (last_received, receive) = watch::channel(None);
        let (hold, mut closed) = tokio::sync::oneshot::channel::<()>();
        let reader = tokio::spawn(async { Err(Error::Closed) });
        let callback = tokio::spawn(async move {
            let _hold = hold;
            std::future::pending::<()>().await;
        });
        tokio::task::yield_now().await;
        let subscription = Subscription {
            reader: Some(reader),
            callback: Some(callback),
            last_received: receive,
            evicted: Arc::new(AtomicU64::new(0)),
            shutdown: watch::channel(false).0,
            cleanup: None,
        };
        assert!(matches!(subscription.close().await, Err(Error::Closed)));
        assert!(matches!(
            closed.try_recv(),
            Err(tokio::sync::oneshot::error::TryRecvError::Closed)
        ));
        drop(last_received);
    }

    #[derive(Clone, Debug, PartialEq)]
    #[repr(C)]
    struct TestSample {
        value: i32,
    }

    crate::impl_dds_type!(TestSample, NativeTestSample, "TestSample", &[] as &[u8], &[] as &[u8], { value: i32 });

    // A reader without a native listener allows tests to choose which of the
    // two history-cache consumers observes a sample first, deterministically.
    async fn unobserved_subscriber(
        factory: &ChannelFactory,
        topic_name: &str,
    ) -> ChannelSubscriber<TestSample> {
        let factory = factory.entities.clone();
        let topic = topic_name.to_owned();
        let name = topic.clone();
        let (last_received, _) = watch::channel(None);
        let arrival = ArrivalTracker::new(last_received.clone());
        let runtime = Handle::current();
        let resource = tokio::task::spawn_blocking(move || {
            let topic = factory
                .participant
                .create_topic::<TestSample>(&name)
                .unwrap();
            let reader =
                DataReader::with_qos(&factory.subscriber, &topic, factory.qos.reader.as_ref())
                    .unwrap();
            Arc::new(DeferredDrop::new(
                ReaderEntities {
                    reader,
                    arrival,
                    _factory: factory,
                },
                runtime,
            ))
        })
        .await
        .unwrap();
        ChannelSubscriber {
            resource,
            available: Arc::new(Notify::new()),
            pending: Arc::new(Mutex::new(VecDeque::new())),
            last_received,
            topic,
        }
    }

    async fn observe(subscriber: &ChannelSubscriber<TestSample>, arrival: Instant) {
        let resource = subscriber.resource.clone();
        tokio::task::spawn_blocking(move || {
            resource.arrival.observe(&resource.reader, arrival).unwrap();
        })
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn startup_configuration_supports_shared_domain_ownership() {
        let first = test_factory(8).await;
        let second = ChannelFactory::new(first.domain_id()).await.unwrap();
        assert_eq!(first.domain_id(), second.domain_id());
        let topic = format!("unitree_shared_domain_{}", std::process::id());
        let subscriber = first.subscriber::<TestSample>(&topic).await.unwrap();
        let publisher = second.publisher::<TestSample>(&topic).await.unwrap();
        first.close().await.unwrap();
        second.close().await.unwrap();
        // Each endpoint retains its participant and the shared implicit domain.
        publisher
            .write_with_wait(TestSample { value: 42 }, Duration::from_secs(2))
            .await
            .unwrap();
        assert_eq!(
            tokio::time::timeout(Duration::from_secs(5), subscriber.recv())
                .await
                .unwrap()
                .unwrap(),
            TestSample { value: 42 }
        );
        publisher.close().await.unwrap();
        subscriber.close().await.unwrap();
    }

    #[tokio::test]
    async fn take_before_listener_records_valid_arrival_exactly_once() {
        let factory = test_factory(6).await;
        let topic = format!("unitree_arrival_order_{}", std::process::id());
        let subscriber = unobserved_subscriber(&factory, &topic).await;
        let publisher = factory.publisher::<TestSample>(&topic).await.unwrap();
        publisher
            .write_with_wait(TestSample { value: 42 }, Duration::from_secs(2))
            .await
            .unwrap();
        let before_take = Instant::now();
        assert_eq!(
            tokio::time::timeout(Duration::from_secs(5), subscriber.recv())
                .await
                .unwrap()
                .unwrap(),
            TestSample { value: 42 }
        );
        let received = subscriber.last_data_available_time().unwrap();
        assert!(received >= before_take);
        observe(&subscriber, Instant::now()).await;
        assert_eq!(subscriber.last_data_available_time(), Some(received));
        publisher.close().await.unwrap();
        subscriber.close().await.unwrap();
        factory.close().await.unwrap();
    }

    #[tokio::test]
    async fn old_backlog_and_disposal_preserve_original_arrival_time() {
        let factory = test_factory_with_qos(
            7,
            ChannelQos {
                reader: Some(Qos::builder().keep_all().build().unwrap()),
                ..ChannelQos::default()
            },
        )
        .await;
        let topic = format!("unitree_arrival_backlog_{}", std::process::id());
        let subscriber = unobserved_subscriber(&factory, &topic).await;
        let publisher = factory.publisher::<TestSample>(&topic).await.unwrap();
        // More than two native loan batches must all be marked as observed.
        for value in 0..600 {
            publisher
                .write_with_wait(TestSample { value }, Duration::from_secs(2))
                .await
                .unwrap();
        }
        let arrival = Instant::now();
        observe(&subscriber, arrival).await;
        assert_eq!(subscriber.last_data_available_time(), Some(arrival));
        let writer = publisher.resource.clone();
        tokio::task::spawn_blocking(move || writer.writer.dispose(&TestSample { value: 0 }))
            .await
            .unwrap()
            .unwrap();
        observe(&subscriber, Instant::now()).await;
        assert_eq!(subscriber.last_data_available_time(), Some(arrival));
        for value in 0..600 {
            let sample = tokio::time::timeout(Duration::from_secs(5), subscriber.recv())
                .await
                .unwrap()
                .unwrap();
            assert_eq!(sample, TestSample { value });
        }
        assert_eq!(subscriber.last_data_available_time(), Some(arrival));

        // valid_data, rather than ALIVE instance state, is the C++ criterion.
        let writer = publisher.resource.clone();
        tokio::task::spawn_blocking(move || {
            writer.writer.write_dispose(&TestSample { value: 601 })
        })
        .await
        .unwrap()
        .unwrap();
        let disposed_arrival = Instant::now();
        observe(&subscriber, disposed_arrival).await;
        assert_eq!(
            subscriber.last_data_available_time(),
            Some(disposed_arrival)
        );
        assert_eq!(
            tokio::time::timeout(Duration::from_secs(5), subscriber.recv())
                .await
                .unwrap()
                .unwrap(),
            TestSample { value: 601 }
        );
        publisher.close().await.unwrap();
        subscriber.close().await.unwrap();
        factory.close().await.unwrap();
    }

    #[tokio::test]
    async fn localhost_publication_round_trip_and_cancelled_receive() {
        let factory = test_factory(0).await;
        let topic = format!("unitree_sdk2_test_{}", std::process::id());
        let subscriber = factory.subscriber::<TestSample>(&topic).await.unwrap();
        let publisher = factory.publisher::<TestSample>(&topic).await.unwrap();
        assert!(
            tokio::time::timeout(Duration::from_millis(5), subscriber.recv())
                .await
                .is_err()
        );
        assert!(subscriber.last_data_available_time().is_none());
        publisher
            .write_with_wait(TestSample { value: 42 }, Duration::from_secs(2))
            .await
            .unwrap();
        let mut arrivals = subscriber.last_received.subscribe();
        let arrival =
            *tokio::time::timeout(Duration::from_secs(5), arrivals.wait_for(Option::is_some))
                .await
                .unwrap()
                .unwrap();
        tokio::time::sleep(Duration::from_millis(10)).await;
        let sample = tokio::time::timeout(Duration::from_secs(5), subscriber.recv())
            .await
            .unwrap()
            .unwrap();
        assert_eq!(sample, TestSample { value: 42 });
        assert_eq!(subscriber.last_data_available_time(), arrival);
        assert!(publisher.matched_readers() > 0);
        publisher.close().await.unwrap();
        subscriber.close().await.unwrap();
        factory.close().await.unwrap();
    }

    #[tokio::test]
    async fn api_requests_and_responses_round_trip_native_strings_and_sequences() {
        use crate::idl::api::*;
        let factory = test_factory(1).await;
        let identity = RequestIdentity {
            id: i64::MAX - 27,
            api_id: 1001,
        };
        let request = Request {
            header: RequestHeader {
                identity: identity.clone(),
                lease: RequestLease {
                    id: 0x0102_0304_0506_0708,
                },
                policy: RequestPolicy {
                    priority: -17,
                    noreply: true,
                },
            },
            parameter: "{\"text\":\"宇树机器人 🤖 café\",\"escaped\":\"\\n\\t\\\"\"}".into(),
            binary: (0..=255).collect(),
        };
        let request = native_round_trip(&factory, "request", request).await;
        assert_eq!(request.binary.first(), Some(&0));
        assert_eq!(request.binary.last(), Some(&255));
        let response = Response {
            header: ResponseHeader {
                identity,
                status: ResponseStatus { code: -3206 },
            },
            data: "收到：机器人 ✓\n\"quoted\"".into(),
            binary: vec![0, 255, 0, 128, 255],
        };
        native_round_trip(&factory, "response", response).await;
        native_round_trip(&factory, "request_empty", Request::default()).await;
        native_round_trip(&factory, "response_empty", Response::default()).await;
        factory.close().await.unwrap();
    }

    #[tokio::test]
    async fn callback_panic_stops_the_receive_task_and_close_reports_it() {
        let factory = test_factory(4).await;
        let topic = format!("unitree_callback_panic_{}", std::process::id());
        let subscription = factory
            .subscribe::<TestSample, _, _>(&topic, 1, |_| async {
                panic!("intentional callback panic");
            })
            .await
            .unwrap();
        let publisher = factory.publisher::<TestSample>(&topic).await.unwrap();
        publisher
            .write_with_wait(TestSample { value: 1 }, Duration::from_secs(2))
            .await
            .unwrap();
        tokio::time::timeout(Duration::from_secs(5), async {
            while !subscription.reader.as_ref().unwrap().is_finished() {
                tokio::task::yield_now().await;
            }
        })
        .await
        .unwrap();
        assert!(matches!(subscription.close().await, Err(Error::Task(error)) if error.is_panic()));
        assert_eq!(Arc::strong_count(&factory.entities), 2);
        publisher.close().await.unwrap();
        assert_eq!(Arc::strong_count(&factory.entities), 1);
        factory.close().await.unwrap();
    }

    #[tokio::test]
    async fn queued_callback_evicts_oldest_while_handler_is_busy() {
        // Preserve all native samples so this test exercises application queue
        // overload independently of the reader's default KeepLast(1) history.
        let qos = ChannelQos {
            reader: Some(Qos::builder().keep_all().build().unwrap()),
            ..ChannelQos::default()
        };
        let factory = test_factory_with_qos(5, qos).await;
        let topic = format!("unitree_callback_queue_{}", std::process::id());
        let (received, mut values) = tokio::sync::mpsc::channel(8);
        let unblock = Arc::new(Notify::new());
        let handler_gate = unblock.clone();
        let subscription = factory
            .subscribe::<TestSample, _, _>(&topic, 1, move |sample| {
                let received = received.clone();
                let unblock = handler_gate.clone();
                async move {
                    received.send(sample.value).await.unwrap();
                    if sample.value == 0 {
                        unblock.notified().await;
                    }
                }
            })
            .await
            .unwrap();
        let publisher = factory.publisher::<TestSample>(&topic).await.unwrap();
        publisher
            .write_with_wait(TestSample { value: 0 }, Duration::from_secs(2))
            .await
            .unwrap();
        assert_eq!(
            tokio::time::timeout(Duration::from_secs(5), values.recv())
                .await
                .unwrap(),
            Some(0)
        );
        for value in 1..=3 {
            publisher.write(TestSample { value }).await.unwrap();
        }
        tokio::time::timeout(Duration::from_secs(5), async {
            while subscription.evicted_messages() < 2 {
                tokio::task::yield_now().await;
            }
        })
        .await
        .unwrap();
        assert_eq!(subscription.evicted_messages(), 2);
        unblock.notify_one();
        assert_eq!(
            tokio::time::timeout(Duration::from_secs(5), values.recv())
                .await
                .unwrap(),
            Some(3)
        );
        subscription.close().await.unwrap();
        publisher.close().await.unwrap();
        factory.close().await.unwrap();
    }

    #[cfg(any(
        feature = "go2",
        feature = "b2",
        feature = "h1",
        feature = "a2",
        feature = "as2",
        feature = "g1"
    ))]
    #[tokio::test]
    async fn go2_low_command_native_nested_arrays_and_crc() {
        use crate::idl::{go2::LowCmd, test_support::Sample};
        let factory = test_factory(2).await;
        let mut command = LowCmd::sample(&mut 0);
        command.wireless_remote = std::array::from_fn(|index| if index % 2 == 0 { 0 } else { 255 });
        command.update_crc();
        let received = native_round_trip(&factory, "go2_lowcmd", command).await;
        assert!(received.verify_crc());
        factory.close().await.unwrap();
    }

    #[cfg(any(feature = "g1", feature = "h1", feature = "h2", feature = "r1"))]
    #[tokio::test]
    async fn humanoid_low_command_native_nested_arrays_and_crc() {
        use crate::idl::{hg::LowCmd, test_support::Sample};
        let factory = test_factory(3).await;
        let mut command = LowCmd::sample(&mut 93);
        command.update_crc();
        let received = native_round_trip(&factory, "hg_lowcmd", command).await;
        assert!(received.verify_crc());
        factory.close().await.unwrap();
    }
}
