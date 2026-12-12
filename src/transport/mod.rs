//! 异步发布/订阅传输层与 QoS 策略。
//!
//! 实体创建、历史缓存读取、写入和删除均在 Tokio 阻塞线程池中执行。
//! 原生监听器记录到达事件并唤醒 Tokio 任务；用户回调不会在底层接收线程中执行。
//! 若要求确定性地释放传输资源，应在关闭运行时之前关闭这些资源。

mod arrival;
#[cfg(test)]
mod async_tests;
pub(crate) mod cyclonedds;

#[cfg(test)]
pub(crate) use cyclonedds::CdrDeserializer;
#[cfg(test)]
pub(crate) use cyclonedds::CdrEncoding;
#[cfg(test)]
pub(crate) use cyclonedds::CdrSerializer;
pub use cyclonedds::DataRepresentation;
pub use cyclonedds::DdsField;
pub use cyclonedds::DdsType;
pub use cyclonedds::DestinationOrder;
pub use cyclonedds::Durability;
pub use cyclonedds::FieldKind;
pub use cyclonedds::History;
pub use cyclonedds::IgnoreLocalKind;
pub use cyclonedds::Liveliness;
pub use cyclonedds::NativeSequence;
pub use cyclonedds::OpsBuilder;
pub use cyclonedds::Ownership;
pub use cyclonedds::PresentationAccessScope;
pub use cyclonedds::Qos;
pub use cyclonedds::QosBuilder;
pub use cyclonedds::Reliability;
pub use cyclonedds::TransportError;
pub use cyclonedds::TransportResult;
pub use cyclonedds::TypeConsistency;
pub use cyclonedds::TypeConsistencyPolicy;
pub use cyclonedds::WriteArena;

use crate::Error;
use crate::Result;
use crate::runtime::codec::escape_xml_attr;
use crate::runtime::collections::BoundedQueue;
use arrival::ArrivalTracker;
use cyclonedds::DataReader;
use cyclonedds::DataWriter;
use cyclonedds::DomainParticipant;
use cyclonedds::Listener;
use cyclonedds::Publisher;
use cyclonedds::Subscriber;
use std::collections::VecDeque;
use std::future::Future;
use std::ops::Deref;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::OnceLock;
use std::sync::Weak;
use std::sync::atomic::AtomicU32;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use std::time::Duration;
use std::time::Instant;
use tokio::runtime::Handle;
use tokio::sync::Mutex;
use tokio::sync::Notify;
use tokio::sync::OwnedMutexGuard;
use tokio::sync::watch;
use tokio::task::JoinHandle;

pub const CHANNEL_PREFIX: &str = "rt/api/";
pub const REQUEST_SUFFIX: &str = "/request";
pub const RESPONSE_SUFFIX: &str = "/response";

pub fn request_topic(service: &str) -> String {
    format!("{CHANNEL_PREFIX}{service}{REQUEST_SUFFIX}")
}
pub fn response_topic(service: &str) -> String {
    format!("{CHANNEL_PREFIX}{service}{RESPONSE_SUFFIX}")
}

/// 原生 QoS 策略。未指定的策略沿用上游工厂使用的 CycloneDDS 默认值。
/// 构建器由 [`crate::transport::Qos`] 提供。
#[derive(Clone, Default)]
pub struct ChannelQos {
    pub participant: Option<Qos>,
    pub publisher: Option<Qos>,
    pub subscriber: Option<Qos>,
    pub topic: Option<Qos>,
    pub writer: Option<Qos>,
    pub reader: Option<Qos>,
}

// 原生实体析构可能等待网络线程退出。创建实体时捕获运行时，
// 确保析构函数不会在异步工作线程中等待这些线程。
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
        // 其他使用方（包括尚未完成的写入操作）各自保留引用。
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

/// 显式持有所有权的参与者。克隆此工厂可共享其 DDS 域。
#[derive(Clone)]
pub struct ChannelFactory {
    entities: Arc<DeferredDrop<FactoryEntities>>,
    domain_id: u32,
}
impl ChannelFactory {
    /// 使用进程启动时的 DDS 配置创建参与者。
    ///
    /// 在启动应用前设置 `CYCLONEDDS_URI` 以选择网络接口。
    /// CycloneDDS 首次创建指定域时读取该配置；已有域中的参与者复用该域的配置。
    /// 未设置时，CycloneDDS 使用默认的网络选择方式。
    /// 此构造函数不会修改环境变量，也不会重新配置已有域。
    pub async fn new(domain_id: u32) -> Result<Self> {
        Self::with_qos(domain_id, ChannelQos::default()).await
    }

    /// 在启动时选择网络接口，然后异步创建参与者。
    ///
    /// 接口参数是操作系统接口名（例如 `eth0`），而非 IP 地址。
    /// 无效名称（空字符串、空白、控制字符或无效 XML 字符）会产生
    /// [`Error::InvalidParameter`]，且不会修改环境变量。
    /// CycloneDDS 会在返回的 future 被轮询时检查接口是否存在。
    ///
    /// # 启动要求
    ///
    /// **仅可在进程单线程启动阶段调用，且必须早于 Tokio 运行时、DDS 实体或任何其他线程的创建。**
    /// 此普通 `fn` 会立即设置 `CYCLONEDDS_URI`；仅 DDS 创建操作延迟到返回的 future 中执行。
    /// 不要在 `#[tokio::main]` 内调用它。
    ///
    /// 虽然调用方无需使用 `unsafe` 块，但此接口封装了 [`std::env::set_var`]。
    /// 在 Unix 上，其他线程并发访问环境变量（包括原生库访问以及 DNS 解析等隐式读取）
    /// 可能导致未定义行为。SDK 无法强制满足此进程级前置条件；
    /// SDK 内部的互斥锁也无法保护 SDK 之外的访问。
    ///
    /// # 配置作用范围
    ///
    /// 使用针对 `domain_id` 的 XML 完整替换现有 `CYCLONEDDS_URI`，不会合并设置。
    /// 此变更影响当前进程及随后继承其环境的子进程，不影响父 shell 或系统设置。
    /// 丢弃 future、初始化失败或关闭工厂均不会恢复旧值。
    /// 初始化完成前应保持配置不变。已有 DDS 域保留原配置。
    /// 若多个域需要不同设置，应在启动时提供合并后的 XML，并使用 [`Self::new`]。
    ///
    /// 在构建 Tokio 前调用此方法的方式，请参见本 crate 的启动示例。
    pub fn with_interface(
        domain_id: u32,
        network_interface: &str,
    ) -> impl Future<Output = Result<Self>> + Send + 'static + use<> {
        let configured = interface_config(domain_id, network_interface).map(|xml| {
            // 文档要求的单线程启动限制是 Unix 上调用 set_var 的必要条件。
            // 这是调用方的责任，并非此封装能够保证的条件。不要将其移入 future：
            // 轮询通常发生在 Tokio 启动线程之后。
            unsafe { std::env::set_var("CYCLONEDDS_URI", xml) };
        });
        async move {
            configured?;
            Self::new(domain_id).await
        }
    }

    /// 应用参与者和端点的 QoS 策略。网络配置仍来自 `CYCLONEDDS_URI`，
    /// 详见 [`Self::new`]。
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
        // DdsTopicChannel::SetWriter 在返回前预留 100 毫秒用于发现。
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
                    // 在 DDS 接收线程中记录到达时间，避免使用应用延迟读取历史缓存时的时间。
                    let arrival = Instant::now();
                    candidate.send_replace(Some(arrival));
                    // 弱引用避免形成读取器 -> 监听器 -> 读取器的所有权环。
                    // 读取会将样本标记为已观测，因此后续读取缓存不会刷新其到达时间。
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
            // 仅此构造函数设置该关联。瞬态本地数据可能在 create_reader 返回前触发监听器。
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

    /// 执行异步回调。容量非零且回调处理速度不足时，
    /// 使用 C++ SDK 的最旧消息淘汰策略。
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
        // 保留读取器，直到 close 等待订阅任务结束，
        // 并等待所有无法取消的原生缓存读取操作完成。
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
    /// 与 C++ 写入器的发现宽限期保持一致：等待指定时长的一半，最长一秒，
    /// 每次等待 10 毫秒。结束时即使没有匹配的读取器也会写入；此参数不是写入截止时间。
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
    // 上游先接收整数微秒数，再将其减半。若保留不足一微秒的小数部分，
    // 在请求等待 20,001 微秒等边界处会多等待一个 10 毫秒片段。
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
    // 已取消的接收操作仍可能在阻塞线程池中执行原生取样。
    // 仅当操作完成后，才释放其持有的缓冲区守卫。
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

    /// 接收下一个有效样本。并发接收按顺序执行；
    /// 取消接收会保留缓冲消息，供下一次调用使用。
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
            // 原生观测与取样共享一个短时锁。该锁操作及原生样本转换
            // 均应在 Tokio 异步工作线程之外执行。将持有所有权的缓冲区守卫移入任务，
            // 也能在原生取样开始后接收被取消时保留数据。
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

/// 持有回调订阅，并在析构时取消订阅。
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
    let escaped = escape_xml_attr(network_interface);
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
    use super::ChannelFactory;
    use super::ChannelQos;

    const LOOPBACK_XML: &str = include_str!("../../config/cyclonedds-loopback.xml");

    fn is_loopback_config(value: Option<&str>) -> bool {
        value.is_some_and(|xml| xml.trim() == LOOPBACK_XML.trim())
    }

    pub(crate) async fn factory(domain_id: u32, qos: ChannelQos) -> ChannelFactory {
        // 在创建原生实体前检查：这些测试绝不能回退到自动选择网络接口。
        // 测试启动器在进程启动前设置环境变量；测试本身不修改全局环境状态。
        let config = std::env::var("CYCLONEDDS_URI").ok();
        assert!(
            is_loopback_config(config.as_deref()),
            "DDS tests require the loopback XML in CYCLONEDDS_URI; run sh bin/check.sh or follow the README test commands"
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
    use super::ArrivalTracker;
    use super::ChannelFactory;
    use super::ChannelQos;
    use super::ChannelSubscriber;
    use super::DdsType;
    use super::DeferredDrop;
    use super::Error;
    use super::Qos;
    use super::ReaderEntities;
    use super::Subscription;
    use super::buffer_samples;
    use super::interface_config;
    use super::reader_wait_budget;
    use super::request_topic;
    use super::response_topic;
    use super::test_support;
    use super::validate_topic;
    use crate::transport::DataReader;
    use std::collections::VecDeque;
    use std::sync::Arc;
    use std::sync::atomic::AtomicU64;
    use std::time::Duration;
    use std::time::Instant;
    use tokio::runtime::Handle;
    use tokio::sync::Mutex;
    use tokio::sync::Notify;
    use tokio::sync::watch;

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
        // 比较在归还 DDS 借用并删除两个端点后进行，
        // 因此字符串和序列必须拥有解码后存储空间的所有权。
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

    // 不带原生监听器的读取器使测试能够确定性地选择
    // 两个历史缓存消费者中哪一个先观测到样本。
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
        // 每个端点均保留其参与者及共享的隐式域。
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
        // 超过两批原生借用的所有样本都必须标记为已观测。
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

        // C++ 的判断依据是 valid_data，而非 ALIVE 实例状态。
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
        use crate::protocol::idl::api::Request;
        use crate::protocol::idl::api::RequestHeader;
        use crate::protocol::idl::api::RequestIdentity;
        use crate::protocol::idl::api::RequestLease;
        use crate::protocol::idl::api::RequestPolicy;
        use crate::protocol::idl::api::Response;
        use crate::protocol::idl::api::ResponseHeader;
        use crate::protocol::idl::api::ResponseStatus;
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
        // 保留所有原生样本，使本测试可独立验证应用队列过载，
        // 不受读取器默认 KeepLast(1) 历史策略的影响。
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
        use crate::protocol::idl::go2::LowCmd;
        use crate::protocol::idl::test_support::Sample;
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
        use crate::protocol::idl::hg::LowCmd;
        use crate::protocol::idl::test_support::Sample;
        let factory = test_factory(3).await;
        let mut command = LowCmd::sample(&mut 93);
        command.update_crc();
        let received = native_round_trip(&factory, "hg_lowcmd", command).await;
        assert!(received.verify_crc());
        factory.close().await.unwrap();
    }
}
