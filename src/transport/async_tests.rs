//! 在单个 Tokio 工作线程上测试原生阻塞操作与转换任务。

use super::ChannelPublisher;
use super::ChannelQos;
use crate::Error;
use crate::protocol::idl::ros2::StringMsg;
use crate::testing::transport;
use crate::transport::DdsType;
use crate::transport::Qos;
use crate::transport::Reliability;
use crate::transport::TransportError;
use crate::transport::TransportResult;
use crate::transport::WriteArena;
use std::future::Future;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::time::Duration;
use std::time::Instant;
use tokio::sync::Notify;
use tokio::sync::watch;

const BLOCKING_TIME: Duration = Duration::from_millis(300);
const MIN_BLOCKING_TIME: Duration = Duration::from_millis(250);
const TICK: Duration = Duration::from_millis(10);
// 虚拟化 CI（尤其是 macOS）在并发测试下存在定时器合并与调度抖动，
// 300ms 窗口内可能仅触发 8~9 次 10ms 定时；真正阻塞时 ticks 会退化至 0~1 且 max_gap >= 300ms。
const MIN_TICKS: usize = 5;
const MAX_SCHEDULING_GAP: Duration = Duration::from_millis(150);

struct Scheduling {
    ticks: usize,
    max_gap: Duration,
}

/// 计时任务与被测 future 使用同一个单线程运行时。
/// 同时测量最后一段间隔，避免工作线程阻塞至操作结束后，
/// 因计时任务在下一次触发前被停止而导致测试误通过。
async fn while_ticking<F: Future>(operation: F) -> (F::Output, Duration, Scheduling) {
    let (ready, started) = tokio::sync::oneshot::channel();
    let (stop, mut stopped) = watch::channel(false);
    let ticker = tokio::spawn(async move {
        let mut previous = Instant::now();
        let mut scheduling = Scheduling {
            ticks: 0,
            max_gap: Duration::ZERO,
        };
        ready.send(()).unwrap();
        loop {
            let done = tokio::select! {
                _ = stopped.changed() => true,
                _ = tokio::time::sleep(TICK) => false,
            };
            let now = Instant::now();
            scheduling.max_gap = scheduling.max_gap.max(now.duration_since(previous));
            previous = now;
            if done {
                return scheduling;
            }
            scheduling.ticks += 1;
        }
    });
    started.await.unwrap();
    let started = Instant::now();
    let result = operation.await;
    let elapsed = started.elapsed();
    stop.send(true).unwrap();
    (result, elapsed, ticker.await.unwrap())
}

fn assert_worker_progress(label: &str, elapsed: Duration, scheduling: Scheduling) {
    eprintln!(
        "{label}: {elapsed:?}, Tokio ticks: {}, maximum scheduling gap: {:?}",
        scheduling.ticks, scheduling.max_gap
    );
    assert!(
        elapsed >= MIN_BLOCKING_TIME,
        "test must exercise real blocking work: {elapsed:?}"
    );
    assert!(
        scheduling.ticks >= MIN_TICKS,
        "single Tokio worker made only {} timer ticks during {elapsed:?}",
        scheduling.ticks
    );
    assert!(
        scheduling.max_gap < MAX_SCHEDULING_GAP,
        "Tokio worker was stalled for {:?} during {elapsed:?}",
        scheduling.max_gap
    );
}

async fn wait_for_match<T: DdsType + Sync>(publisher: &ChannelPublisher<T>) {
    tokio::time::timeout(Duration::from_secs(5), async {
        while publisher.matched_readers() == 0 {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "current_thread")]
async fn reliable_native_write_timeout_does_not_stall_the_tokio_worker() {
    // 使用 KeepAll 的可靠本地读取器无法淘汰第一个样本。
    // CycloneDDS 的本地投递路径会重试第二次写入，直到写入器的 max_blocking_time 到期
    // （见 dds_write.c 中的本地失败处理函数）。
    let bounded = Qos::builder()
        .reliability(Reliability::Reliable, BLOCKING_TIME.as_nanos() as i64)
        .keep_all()
        .resource_limits(1, 1, 1)
        .build()
        .unwrap();
    // 此辅助函数在创建任何原生实体前断言配置与仓库中的回环 XML 完全一致；
    // 测试不会修改进程级配置。
    let factory = transport::factory(
        200,
        ChannelQos {
            reader: Some(bounded.clone()),
            writer: Some(bounded),
            ..ChannelQos::default()
        },
    )
    .await;
    let topic = format!("unitree_async_backpressure_{}", std::process::id());
    let subscriber = factory.subscriber::<StringMsg>(&topic).await.unwrap();
    let publisher = factory.publisher::<StringMsg>(&topic).await.unwrap();
    wait_for_match(&publisher).await;
    publisher
        .write(StringMsg {
            data: "first".into(),
        })
        .await
        .unwrap();
    tokio::time::timeout(Duration::from_secs(5), async {
        while subscriber.last_data_available_time().is_none() {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .unwrap();

    let (result, elapsed, scheduling) = while_ticking(publisher.write(StringMsg {
        data: "reader history is full".into(),
    }))
    .await;
    assert!(
        matches!(result, Err(Error::Transport(TransportError::Timeout))),
        "expected native reliable-write timeout, got {result:?}"
    );
    assert_worker_progress("native reliable-write timeout", elapsed, scheduling);
    // 监听器通过 read() 观测样本，因此不得消耗导致背压的样本。
    assert_eq!(subscriber.recv().await.unwrap().data, "first");
    publisher.close().await.unwrap();
    subscriber.close().await.unwrap();
    factory.close().await.unwrap();
}

static READ_STARTED: Notify = Notify::const_new();
static READ_CONVERSIONS: AtomicUsize = AtomicUsize::new(0);

#[derive(Debug, Clone, PartialEq)]
struct SlowString(StringMsg);

// 原生表示、描述符和元数据与 StringMsg 完全一致。
// 刻意加入的延迟用于模拟昂贵的转换，不改变 ABI，
// 也不允许 DDS 拥有的指针逸出到返回的 Rust 值中。
unsafe impl DdsType for SlowString {
    type Native = <StringMsg as DdsType>::Native;

    fn type_name() -> &'static str {
        StringMsg::type_name()
    }
    fn ops() -> Vec<u32> {
        StringMsg::ops()
    }
    fn type_metadata_blobs() -> Option<(&'static [u8], &'static [u8])> {
        StringMsg::type_metadata_blobs()
    }
    fn to_native(&self, arena: &mut WriteArena) -> TransportResult<Self::Native> {
        std::thread::sleep(BLOCKING_TIME);
        self.0.to_native(arena)
    }
    unsafe fn from_native(native: &Self::Native) -> TransportResult<Self> {
        READ_CONVERSIONS.fetch_add(1, Ordering::SeqCst);
        READ_STARTED.notify_one();
        // 取消第一次 recv() 时，保持原生借用有效。
        std::thread::sleep(BLOCKING_TIME);
        unsafe { StringMsg::from_native(native) }.map(Self)
    }
}

#[tokio::test(flavor = "current_thread")]
async fn expensive_native_conversions_allow_progress_and_cancelled_receive_keeps_data() {
    let factory = transport::factory(201, ChannelQos::default()).await;
    let topic = format!("unitree_async_conversion_{}", std::process::id());
    let subscriber = Arc::new(factory.subscriber::<SlowString>(&topic).await.unwrap());
    let publisher = factory.publisher::<SlowString>(&topic).await.unwrap();
    wait_for_match(&publisher).await;
    let expected = SlowString(StringMsg {
        data: "native loan survives cancellation 🤖".into(),
    });

    let (result, elapsed, scheduling) = while_ticking(publisher.write(expected.clone())).await;
    result.unwrap();
    assert_worker_progress("slow to_native conversion", elapsed, scheduling);

    let (received, elapsed, scheduling) = while_ticking(async {
        let subscriber_for_cancelled_receive = subscriber.clone();
        let receive = tokio::spawn(async move { subscriber_for_cancelled_receive.recv().await });
        tokio::time::timeout(Duration::from_secs(5), READ_STARTED.notified())
            .await
            .unwrap();
        // 取消发生在真正的原生取样之后，此时阻塞线程池中的转换操作
        // 仍持有其借用和待处理缓冲区守卫。
        receive.abort();
        assert!(receive.await.unwrap_err().is_cancelled());
        tokio::time::timeout(Duration::from_secs(5), subscriber.recv())
            .await
            .unwrap()
            .unwrap()
    })
    .await;
    assert_worker_progress(
        "slow from_native conversion with cancellation",
        elapsed,
        scheduling,
    );
    assert_eq!(received, expected);
    assert_eq!(READ_CONVERSIONS.load(Ordering::SeqCst), 1);

    publisher.close().await.unwrap();
    let subscriber =
        Arc::try_unwrap(subscriber).unwrap_or_else(|_| panic!("receive retained subscriber"));
    subscriber.close().await.unwrap();
    factory.close().await.unwrap();
}
