//! Exercise native blocking and conversion work on a single Tokio worker.

use super::*;
use crate::dds::{DdsError, DdsResult, Reliability, WriteArena};
use crate::idl::ros2::StringMsg;
use std::sync::atomic::AtomicUsize;

const BLOCKING_TIME: Duration = Duration::from_millis(300);
const MIN_BLOCKING_TIME: Duration = Duration::from_millis(250);
const TICK: Duration = Duration::from_millis(10);
const MAX_SCHEDULING_GAP: Duration = Duration::from_millis(150);

struct Scheduling {
    ticks: usize,
    max_gap: Duration,
}

/// The ticker uses the same current-thread runtime as the tested future.
/// Measure the final gap as well, so a worker blocked until the operation
/// returns cannot pass merely because the ticker is stopped before its next tick.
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
        scheduling.ticks >= 10,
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
    // A reliable local reader with KeepAll cannot evict the first sample.
    // CycloneDDS's local delivery path retries the second write until the
    // writer max_blocking_time expires (dds_write.c's local failure handler).
    let bounded = Qos::builder()
        .reliability(Reliability::Reliable, BLOCKING_TIME.as_nanos() as i64)
        .keep_all()
        .resource_limits(1, 1, 1)
        .build()
        .unwrap();
    // This helper asserts the exact checked-in loopback XML before creating
    // any native entity; the test never changes process-wide configuration.
    let factory = test_support::factory(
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
        matches!(result, Err(Error::Dds(DdsError::Timeout))),
        "expected native reliable-write timeout, got {result:?}"
    );
    assert_worker_progress("native reliable-write timeout", elapsed, scheduling);
    // The listener observes samples with read(), so it must not have consumed
    // the sample that caused backpressure.
    assert_eq!(subscriber.recv().await.unwrap().data, "first");
    publisher.close().await.unwrap();
    subscriber.close().await.unwrap();
    factory.close().await.unwrap();
}

static READ_STARTED: Notify = Notify::const_new();
static READ_CONVERSIONS: AtomicUsize = AtomicUsize::new(0);

#[derive(Debug, Clone, PartialEq)]
struct SlowString(StringMsg);

// The native representation, descriptor and metadata are exactly StringMsg's.
// The intentional delays model expensive conversion without changing its ABI
// or allowing DDS-owned pointers to escape into the returned Rust value.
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
    fn to_native(&self, arena: &mut WriteArena) -> DdsResult<Self::Native> {
        std::thread::sleep(BLOCKING_TIME);
        self.0.to_native(arena)
    }
    unsafe fn from_native(native: &Self::Native) -> DdsResult<Self> {
        READ_CONVERSIONS.fetch_add(1, Ordering::SeqCst);
        READ_STARTED.notify_one();
        // Keep the native loan live across cancellation of the first recv().
        std::thread::sleep(BLOCKING_TIME);
        unsafe { StringMsg::from_native(native) }.map(Self)
    }
}

#[tokio::test(flavor = "current_thread")]
async fn expensive_native_conversions_allow_progress_and_cancelled_receive_keeps_data() {
    let factory = test_support::factory(201, ChannelQos::default()).await;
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
        // Cancellation happens after the actual native take, while conversion
        // still owns its loan and pending-buffer guard on the blocking pool.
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
