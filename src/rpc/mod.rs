//! Request/reply clients over Unitree `rt/api/<service>` topics.
//!
//! Response delivery, failure, timeout, and cancellation all remove pending calls.

mod lease;
pub use lease::{LeaseClient, LeaseContext};

use crate::{
    Error, Result,
    channel::{ChannelFactory, ChannelPublisher},
    idl::api::{Request, RequestHeader, RequestIdentity, RequestLease, RequestPolicy, Response},
};
use std::{
    collections::HashMap,
    future::Future,
    pin::Pin,
    sync::{
        Arc, Mutex, MutexGuard, OnceLock,
        atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering},
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tokio::{
    sync::{Notify, oneshot},
    task::JoinHandle,
};

pub const INTERNAL_API_ID_MAX: i32 = 100;
pub const API_VERSION: i32 = 1;
pub const API_NOOP: i32 = 2;
pub const API_LEASE_APPLY: i32 = 101;
pub const API_LEASE_RENEWAL: i32 = 102;
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(1);

/// A send-only transport for integrating an existing DDS participant.
pub trait RequestSender: Send + Sync + 'static {
    fn send(
        &self,
        request: Request,
        timeout: Duration,
    ) -> Pin<Box<dyn Future<Output = Result<()>> + Send + '_>>;
}

impl RequestSender for ChannelPublisher<Request> {
    fn send(
        &self,
        request: Request,
        timeout: Duration,
    ) -> Pin<Box<dyn Future<Output = Result<()>> + Send + '_>> {
        Box::pin(self.write_with_wait(request, timeout))
    }
}

// These locks protect short in-memory operations, never I/O or await points.
// Synchronous removal makes cancellation guards effective during Drop.
#[derive(Default)]
struct Pending {
    entries: Mutex<HashMap<i64, oneshot::Sender<Response>>>,
    closed: AtomicBool,
    closed_notify: Notify,
}
impl Pending {
    fn entries(&self) -> MutexGuard<'_, HashMap<i64, oneshot::Sender<Response>>> {
        self.entries
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
    }
    fn close(&self) {
        let mut entries = self.entries();
        self.closed.store(true, Ordering::Release);
        entries.clear();
        drop(entries);
        self.closed_notify.notify_waiters();
    }
}

/// Routes replies received by a custom transport to waiting calls.
#[derive(Clone)]
pub struct ResponseDispatcher(Arc<Pending>);
impl ResponseDispatcher {
    /// Unknown, cancelled, duplicate, and late responses are ignored.
    pub fn dispatch(&self, response: Response) {
        let sender = self.0.entries().remove(&response.header.identity.id);
        if let Some(sender) = sender {
            let _ = sender.send(response);
        }
    }
    pub fn close(&self) {
        self.0.close();
    }
}
struct PendingGuard {
    pending: Arc<Pending>,
    id: i64,
}
impl Drop for PendingGuard {
    fn drop(&mut self) {
        self.pending.entries().remove(&self.id);
    }
}

struct ClientInner {
    sender: Arc<dyn RequestSender>,
    pending: Arc<Pending>,
    service: String,
    version: String,
    apis: HashMap<i32, i32>,
    timeout_us: AtomicU64,
    receiver_task: Option<JoinHandle<()>>,
}
impl Drop for ClientInner {
    fn drop(&mut self) {
        self.pending.close();
        if let Some(task) = &self.receiver_task {
            task.abort();
        }
    }
}

/// Concurrent client. Clones share timeout and transport state.
#[derive(Clone)]
pub struct RpcClient {
    inner: Arc<ClientInner>,
    lease: Option<LeaseClient>,
}
impl RpcClient {
    /// Subscribe before publishing so an immediate response cannot be missed.
    pub async fn connect(
        factory: &ChannelFactory,
        service: impl Into<String>,
        version: impl Into<String>,
        api_ids: impl IntoIterator<Item = (i32, i32)>,
    ) -> Result<Self> {
        let client = Self::connect_base(factory, service, version, api_ids).await?;
        // C++ Client probes readiness in its constructor and ignores the result.
        let _ = client.noop().await;
        Ok(client)
    }

    async fn connect_base(
        factory: &ChannelFactory,
        service: impl Into<String>,
        version: impl Into<String>,
        api_ids: impl IntoIterator<Item = (i32, i32)>,
    ) -> Result<Self> {
        let service = service.into();
        let subscriber = factory
            .subscriber::<Response>(&format!("rt/api/{service}/response"))
            .await?;
        let publisher = factory
            .publisher::<Request>(&format!("rt/api/{service}/request"))
            .await?;
        let (mut client, dispatcher) =
            Self::with_transport(Arc::new(publisher), service, version, api_ids);
        let task = tokio::spawn(async move {
            while let Ok(response) = subscriber.recv().await {
                dispatcher.dispatch(response);
            }
            dispatcher.close();
        });
        Arc::get_mut(&mut client.inner)
            .expect("new client is uniquely owned")
            .receiver_task = Some(task);
        Ok(client)
    }

    /// Construct around a transport, returning its reply dispatcher.
    pub fn with_transport(
        sender: Arc<dyn RequestSender>,
        service: impl Into<String>,
        version: impl Into<String>,
        api_ids: impl IntoIterator<Item = (i32, i32)>,
    ) -> (Self, ResponseDispatcher) {
        let pending = Arc::new(Pending::default());
        let dispatcher = ResponseDispatcher(pending.clone());
        (
            Self {
                inner: Arc::new(ClientInner {
                    sender,
                    pending,
                    service: service.into(),
                    version: version.into(),
                    apis: api_ids.into_iter().collect(),
                    timeout_us: AtomicU64::new(1_000_000),
                    receiver_task: None,
                }),
                lease: None,
            },
            dispatcher,
        )
    }

    /// Attach a running lease. Internal calls always use lease ID zero.
    pub fn with_lease(mut self, lease: LeaseClient) -> Self {
        self.lease = Some(lease);
        self
    }
    pub fn service_name(&self) -> &str {
        &self.inner.service
    }
    pub fn api_version(&self) -> &str {
        &self.inner.version
    }
    pub fn timeout(&self) -> Duration {
        Duration::from_micros(self.inner.timeout_us.load(Ordering::Relaxed))
    }
    /// Set the reply timeout, truncated to whole microseconds as in C++.
    /// Zero waits indefinitely for a reply, cancellation, or client closure.
    pub fn set_timeout(&self, timeout: Duration) {
        self.inner.timeout_us.store(
            timeout.as_micros().min(u64::MAX as u128) as u64,
            Ordering::Relaxed,
        );
    }
    pub fn lease_id(&self) -> i64 {
        self.lease.as_ref().map_or(0, LeaseClient::id)
    }
    pub async fn wait_lease_applied(&self) -> Result<()> {
        if let Some(lease) = &self.lease {
            lease.wait_applied().await?;
        }
        Ok(())
    }

    /// Stop receiving and fail pending requests. Closing any clone closes all.
    /// An attached lease is independently owned; close it separately to stop
    /// renewal when other clients may still share that lease.
    pub fn close(&self) {
        self.inner.pending.close();
        if let Some(task) = &self.inner.receiver_task {
            task.abort();
        }
    }

    fn policy(&self, api_id: i32) -> Result<(i32, i64)> {
        if api_id <= INTERNAL_API_ID_MAX {
            return Ok((0, 0));
        }
        let priority = *self
            .inner
            .apis
            .get(&api_id)
            .ok_or(Error::ApiNotRegistered(api_id))?;
        Ok((priority, self.lease_id()))
    }

    pub async fn call(&self, api_id: i32, parameter: String) -> Result<String> {
        Ok(self.request(api_id, parameter, Vec::new()).await?.data)
    }
    pub async fn call_binary(
        &self,
        api_id: i32,
        parameter: String,
        binary: Vec<u8>,
    ) -> Result<Vec<u8>> {
        Ok(self.request(api_id, parameter, binary).await?.binary)
    }
    pub async fn call_with_binary(
        &self,
        api_id: i32,
        parameter: String,
        binary: Vec<u8>,
    ) -> Result<String> {
        Ok(self.request(api_id, parameter, binary).await?.data)
    }
    /// Return the complete successful response, including text and binary data.
    pub async fn request(
        &self,
        api_id: i32,
        parameter: String,
        binary: Vec<u8>,
    ) -> Result<Response> {
        check_response_status(self.request_raw(api_id, parameter, binary).await?)
    }

    /// Return a correlated response even when its remote status is nonzero.
    ///
    /// Some C++ device methods parse the response before checking that status.
    /// This preserves their payload and error precedence without weakening the
    /// status checks in [`Self::request`] and the normal call methods.
    pub async fn request_raw(
        &self,
        api_id: i32,
        parameter: String,
        binary: Vec<u8>,
    ) -> Result<Response> {
        let (priority, lease_id) = self.policy(api_id)?;
        self.request_with_policy_raw(
            api_id,
            parameter,
            binary,
            priority,
            lease_id,
            self.timeout(),
        )
        .await
    }
    pub async fn notify(&self, api_id: i32, parameter: String) -> Result<()> {
        self.notify_with_binary(api_id, parameter, Vec::new()).await
    }
    pub async fn notify_with_binary(
        &self,
        api_id: i32,
        parameter: String,
        binary: Vec<u8>,
    ) -> Result<()> {
        let (priority, lease_id) = self.policy(api_id)?;
        let request = make_request(api_id, parameter, binary, priority, lease_id, true);
        self.send(request, self.timeout()).await
    }
    async fn send(&self, request: Request, timeout: Duration) -> Result<()> {
        let closed = self.inner.pending.closed_notify.notified();
        tokio::pin!(closed);
        closed.as_mut().enable();
        if self.inner.pending.closed.load(Ordering::Acquire) {
            return Err(Error::Closed);
        }
        tokio::select! {
            biased;
            _ = closed => Err(Error::Closed),
            result = self.inner.sender.send(request, timeout) => result.map_err(|e| Error::Send(Box::new(e))),
        }
    }
    async fn request_with_policy(
        &self,
        api_id: i32,
        parameter: String,
        binary: Vec<u8>,
        priority: i32,
        lease_id: i64,
        timeout: Duration,
    ) -> Result<Response> {
        check_response_status(
            self.request_with_policy_raw(api_id, parameter, binary, priority, lease_id, timeout)
                .await?,
        )
    }
    async fn request_with_policy_raw(
        &self,
        api_id: i32,
        parameter: String,
        binary: Vec<u8>,
        priority: i32,
        lease_id: i64,
        timeout: Duration,
    ) -> Result<Response> {
        let request = make_request(api_id, parameter, binary, priority, lease_id, false);
        let id = request.header.identity.id;
        let (sender, receiver) = oneshot::channel();
        {
            let mut entries = self.inner.pending.entries();
            if self.inner.pending.closed.load(Ordering::Acquire) {
                return Err(Error::Closed);
            }
            entries.insert(id, sender);
        }
        let _guard = PendingGuard {
            pending: self.inner.pending.clone(),
            id,
        };
        self.send(request, timeout).await?;
        // C++ grants the response its own timeout after publication completes.
        // RequestFuture/MutexCond treat zero microseconds as an untimed wait.
        let response = if timeout.is_zero() {
            receiver.await
        } else {
            tokio::time::timeout(timeout, receiver)
                .await
                .map_err(|_| Error::Timeout { api_id })?
        }
        .map_err(|_| Error::Closed)?;
        if response.header.identity.api_id != i64::from(api_id) {
            return Err(Error::ApiMismatch {
                expected: api_id,
                actual: response.header.identity.api_id,
            });
        }
        Ok(response)
    }
    /// C++ retries send/timeout failure once with a fixed one-second timeout.
    pub async fn server_api_version(&self) -> Result<String> {
        let mut result = Err(Error::Closed);
        for _ in 0..2 {
            result = self
                .request_with_policy(
                    API_VERSION,
                    String::new(),
                    Vec::new(),
                    0,
                    0,
                    DEFAULT_TIMEOUT,
                )
                .await;
            if !matches!(&result, Err(e) if matches!(e.code(), 3102 | 3104)) {
                break;
            }
        }
        Ok(result?.data)
    }
    /// Probe readiness, accepting API-not-implemented from older firmware.
    pub async fn noop(&self) -> Result<()> {
        let mut result = Err(Error::Closed);
        for _ in 0..10 {
            result = self
                .request_with_policy(
                    API_NOOP,
                    String::new(),
                    Vec::new(),
                    0,
                    0,
                    Duration::from_millis(20),
                )
                .await;
            if !matches!(&result, Err(e) if matches!(e.code(), 3102 | 3104)) {
                break;
            }
        }
        match result {
            Ok(_) | Err(Error::Remote(3203)) => Ok(()),
            Err(e) => Err(e),
        }
    }
}

fn check_response_status(response: Response) -> Result<Response> {
    if response.header.status.code != 0 {
        return Err(Error::Remote(response.header.status.code));
    }
    Ok(response)
}

fn next_request_id() -> i64 {
    // IDs are opaque correlation values. Use monotonic elapsed time like C++,
    // an epoch seed to separate processes, and a CAS to avoid same-tick collisions.
    static LAST: AtomicI64 = AtomicI64::new(0);
    static ORIGIN: OnceLock<(Instant, u128)> = OnceLock::new();
    let (origin, seed) = ORIGIN.get_or_init(|| {
        (
            Instant::now(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos(),
        )
    });
    let now = (seed + origin.elapsed().as_nanos()).min((i64::MAX - 1) as u128) as i64;
    let mut previous = LAST.load(Ordering::Relaxed);
    loop {
        let next = now.max(previous.wrapping_add(1));
        match LAST.compare_exchange_weak(previous, next, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => return next,
            Err(actual) => previous = actual,
        }
    }
}
fn make_request(
    api_id: i32,
    parameter: String,
    binary: Vec<u8>,
    priority: i32,
    lease_id: i64,
    noreply: bool,
) -> Request {
    Request {
        header: RequestHeader {
            identity: RequestIdentity {
                id: next_request_id(),
                api_id: i64::from(api_id),
            },
            lease: RequestLease { id: lease_id },
            policy: RequestPolicy { priority, noreply },
        },
        parameter,
        binary,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::idl::api::{ResponseHeader, ResponseStatus};
    use tokio::sync::mpsc;

    struct Sender(mpsc::UnboundedSender<Request>);
    impl RequestSender for Sender {
        fn send(
            &self,
            request: Request,
            _: Duration,
        ) -> Pin<Box<dyn Future<Output = Result<()>> + Send + '_>> {
            Box::pin(async move { self.0.send(request).map_err(|_| Error::Closed) })
        }
    }
    pub(super) fn client_pair() -> (
        RpcClient,
        ResponseDispatcher,
        mpsc::UnboundedReceiver<Request>,
    ) {
        let (sender, receiver) = mpsc::unbounded_channel();
        let (client, dispatcher) = RpcClient::with_transport(
            Arc::new(Sender(sender)),
            "test",
            "1.0",
            [(1001, 7), (1002, 0)],
        );
        (client, dispatcher, receiver)
    }
    pub(super) fn response(request: &Request) -> Response {
        Response {
            header: ResponseHeader {
                identity: request.header.identity.clone(),
                status: ResponseStatus { code: 0 },
            },
            data: "ok".into(),
            binary: vec![1, 2, 3],
        }
    }

    #[tokio::test]
    async fn handles_out_of_order_responses_and_exact_binary() {
        let (client, dispatcher, mut requests) = client_pair();
        let clone = client.clone();
        let first = tokio::spawn(async move { clone.call(1001, "first".into()).await });
        let clone = client.clone();
        let second =
            tokio::spawn(
                async move { clone.call_binary(1002, "second".into(), vec![0, 255]).await },
            );
        let one = requests.recv().await.unwrap();
        let two = requests.recv().await.unwrap();
        assert_ne!(one.header.identity.id, two.header.identity.id);
        for request in [&two, &one] {
            assert!(!request.header.policy.noreply);
            if request.header.identity.api_id == 1001 {
                assert_eq!(request.header.policy.priority, 7);
            } else {
                assert_eq!(request.binary, [0, 255]);
            }
            dispatcher.dispatch(response(request));
        }
        assert_eq!(first.await.unwrap().unwrap(), "ok");
        assert_eq!(second.await.unwrap().unwrap(), [1, 2, 3]);
        assert!(client.inner.pending.entries().is_empty());
    }

    #[tokio::test]
    async fn immediate_response_is_registered_before_send_completes() {
        struct Immediate(Mutex<Option<ResponseDispatcher>>);
        impl RequestSender for Immediate {
            fn send(
                &self,
                request: Request,
                _: Duration,
            ) -> Pin<Box<dyn Future<Output = Result<()>> + Send + '_>> {
                Box::pin(async move {
                    self.0
                        .lock()
                        .unwrap()
                        .as_ref()
                        .unwrap()
                        .dispatch(response(&request));
                    Ok(())
                })
            }
        }
        let sender = Arc::new(Immediate(Mutex::new(None)));
        let (client, dispatcher) =
            RpcClient::with_transport(sender.clone(), "test", "", [(1001, 0)]);
        *sender.0.lock().unwrap() = Some(dispatcher);
        assert_eq!(client.call(1001, String::new()).await.unwrap(), "ok");
    }

    #[tokio::test]
    async fn cancellation_timeout_send_failure_and_close_cleanup() {
        let (client, dispatcher, mut requests) = client_pair();
        let clone = client.clone();
        let call = tokio::spawn(async move { clone.call(1001, String::new()).await });
        let request = requests.recv().await.unwrap();
        call.abort();
        assert!(call.await.unwrap_err().is_cancelled());
        assert!(client.inner.pending.entries().is_empty());
        dispatcher.dispatch(response(&request));
        client.set_timeout(Duration::from_millis(2));
        assert_eq!(
            client.call(1001, String::new()).await.unwrap_err().code(),
            3104
        );
        assert!(client.inner.pending.entries().is_empty());
        drop(requests);
        assert_eq!(
            client.call(1001, String::new()).await.unwrap_err().code(),
            3102
        );
        assert!(client.inner.pending.entries().is_empty());
        client.close();
        assert!(matches!(
            client.call(1001, String::new()).await,
            Err(Error::Closed)
        ));
    }

    #[tokio::test]
    async fn rejects_unregistered_api_without_sending() {
        let (client, _, mut requests) = client_pair();
        assert_eq!(
            client.call(1003, String::new()).await.unwrap_err().code(),
            3103
        );
        assert!(requests.try_recv().is_err());
        client.notify(1, String::new()).await.unwrap();
        let request = requests.recv().await.unwrap();
        assert_eq!(request.header.policy.priority, 0);
        assert_eq!(request.header.lease.id, 0);
    }

    #[tokio::test]
    async fn zero_timeout_waits_for_a_reply_and_remains_cancellable() {
        let (client, dispatcher, mut requests) = client_pair();
        client.set_timeout(Duration::ZERO);
        let clone = client.clone();
        let mut call = tokio::spawn(async move { clone.call(1001, String::new()).await });
        let request = requests.recv().await.unwrap();
        // Poll through multiple timer ticks: zero must not become an immediate
        // timeout, and timing out this borrowed handle must not cancel the call.
        assert!(
            tokio::time::timeout(Duration::from_millis(20), &mut call)
                .await
                .is_err()
        );
        assert_eq!(client.inner.pending.entries().len(), 1);
        dispatcher.dispatch(response(&request));
        assert_eq!(call.await.unwrap().unwrap(), "ok");
        assert!(client.inner.pending.entries().is_empty());

        let clone = client.clone();
        let call = tokio::spawn(async move { clone.call(1001, String::new()).await });
        requests.recv().await.unwrap();
        call.abort();
        assert!(call.await.unwrap_err().is_cancelled());
        assert!(client.inner.pending.entries().is_empty());

        let clone = client.clone();
        let call = tokio::spawn(async move { clone.call(1001, String::new()).await });
        requests.recv().await.unwrap();
        client.close();
        let result = tokio::time::timeout(Duration::from_secs(1), call)
            .await
            .unwrap()
            .unwrap();
        assert!(matches!(result, Err(Error::Closed)));
        assert!(client.inner.pending.entries().is_empty());
    }

    #[tokio::test]
    async fn mismatched_api_and_remote_errors_propagate() {
        for (actual, code, expected) in [(1002, 0, 3105), (1001, 3205, 3205)] {
            let (client, dispatcher, mut requests) = client_pair();
            let task = tokio::spawn(async move { client.call(1001, String::new()).await });
            let request = requests.recv().await.unwrap();
            let mut reply = response(&request);
            reply.header.identity.api_id = actual;
            reply.header.status.code = code;
            dispatcher.dispatch(reply);
            assert_eq!(task.await.unwrap().unwrap_err().code(), expected);
        }
    }

    #[tokio::test]
    async fn raw_responses_preserve_error_payloads_but_still_validate_api_ids() {
        for (actual_api, valid) in [(1001, true), (1002, false)] {
            let (client, dispatcher, mut requests) = client_pair();
            let task =
                tokio::spawn(
                    async move { client.request_raw(1001, String::new(), Vec::new()).await },
                );
            let request = requests.recv().await.unwrap();
            let mut reply = response(&request);
            reply.header.identity.api_id = actual_api;
            reply.header.status.code = 3205;
            reply.data = r#"{"data":4}"#.into();
            dispatcher.dispatch(reply);
            let result = task.await.unwrap();
            if valid {
                let result = result.unwrap();
                assert_eq!(result.header.status.code, 3205);
                assert_eq!(result.data, r#"{"data":4}"#);
                assert_eq!(result.binary, [1, 2, 3]);
            } else {
                assert!(matches!(result, Err(Error::ApiMismatch { .. })));
            }
        }
    }

    #[tokio::test]
    async fn notifications_do_not_allocate_response_futures() {
        let (client, _, mut requests) = client_pair();
        client
            .notify_with_binary(1001, "audio".into(), vec![9])
            .await
            .unwrap();
        let request = requests.recv().await.unwrap();
        assert!(request.header.policy.noreply);
        assert_eq!(request.parameter, "audio");
        assert_eq!(request.binary, [9]);
        assert!(client.inner.pending.entries().is_empty());
    }

    #[tokio::test]
    async fn closing_dispatcher_wakes_pending_calls() {
        let (client, dispatcher, mut requests) = client_pair();
        let task = tokio::spawn(async move { client.call(1001, String::new()).await });
        requests.recv().await.unwrap();
        dispatcher.close();
        assert!(matches!(task.await.unwrap(), Err(Error::Closed)));
    }

    #[tokio::test]
    async fn closing_interrupts_an_incomplete_send() {
        struct NeverSends(mpsc::UnboundedSender<()>);
        impl RequestSender for NeverSends {
            fn send(
                &self,
                _: Request,
                _: Duration,
            ) -> Pin<Box<dyn Future<Output = Result<()>> + Send + '_>> {
                Box::pin(async move {
                    self.0.send(()).unwrap();
                    std::future::pending().await
                })
            }
        }
        let (started, mut waiting) = mpsc::unbounded_channel();
        let (client, _) =
            RpcClient::with_transport(Arc::new(NeverSends(started)), "test", "", [(1001, 0)]);
        let clone = client.clone();
        let task = tokio::spawn(async move { clone.call(1001, String::new()).await });
        waiting.recv().await.unwrap();
        client.close();
        let result = tokio::time::timeout(Duration::from_secs(1), task)
            .await
            .unwrap()
            .unwrap();
        assert!(matches!(result, Err(Error::Closed)));
        assert!(client.inner.pending.entries().is_empty());
    }

    #[tokio::test]
    async fn noop_accepts_legacy_not_implemented() {
        let (client, dispatcher, mut requests) = client_pair();
        let task = tokio::spawn(async move { client.noop().await });
        let request = requests.recv().await.unwrap();
        assert_eq!(request.header.identity.api_id, 2);
        assert!(request.parameter.is_empty());
        let mut reply = response(&request);
        reply.header.status.code = 3203;
        dispatcher.dispatch(reply);
        task.await.unwrap().unwrap();
    }

    #[tokio::test]
    async fn readiness_and_version_retries_use_the_cpp_limits_and_timeouts() {
        struct Failing(Mutex<Vec<(Request, Duration)>>);
        impl RequestSender for Failing {
            fn send(
                &self,
                request: Request,
                timeout: Duration,
            ) -> Pin<Box<dyn Future<Output = Result<()>> + Send + '_>> {
                self.0.lock().unwrap().push((request, timeout));
                Box::pin(async { Err(Error::Closed) })
            }
        }
        let sender = Arc::new(Failing(Mutex::new(Vec::new())));
        let (client, _) = RpcClient::with_transport(sender.clone(), "test", "", []);
        client.set_timeout(Duration::from_secs(99));
        assert_eq!(client.noop().await.unwrap_err().code(), 3102);
        assert_eq!(client.server_api_version().await.unwrap_err().code(), 3102);
        let requests = sender.0.lock().unwrap();
        assert_eq!(requests.len(), 12);
        for (index, (request, timeout)) in requests.iter().enumerate() {
            let (api_id, expected_timeout) = if index < 10 {
                (API_NOOP, Duration::from_millis(20))
            } else {
                (API_VERSION, Duration::from_secs(1))
            };
            assert_eq!(request.header.identity.api_id, i64::from(api_id));
            assert!(request.parameter.is_empty());
            assert_eq!(request.header.lease.id, 0);
            assert_eq!(request.header.policy.priority, 0);
            assert!(!request.header.policy.noreply);
            assert_eq!(*timeout, expected_timeout);
        }
        assert!(client.inner.pending.entries().is_empty());
    }

    #[tokio::test]
    async fn internal_calls_do_not_retry_server_errors() {
        for api_id in [API_NOOP, API_VERSION] {
            let (client, dispatcher, mut requests) = client_pair();
            let task = tokio::spawn(async move {
                if api_id == API_NOOP {
                    client.noop().await.map(|()| String::new())
                } else {
                    client.server_api_version().await
                }
            });
            let request = requests.recv().await.unwrap();
            let mut reply = response(&request);
            reply.header.status.code = 3205;
            dispatcher.dispatch(reply);
            assert!(matches!(task.await.unwrap(), Err(Error::Remote(3205))));
            assert!(requests.try_recv().is_err());
        }
    }

    #[test]
    fn ids_are_unique_across_threads() {
        let handles: Vec<_> = (0..8)
            .map(|_| {
                std::thread::spawn(|| (0..1000).map(|_| next_request_id()).collect::<Vec<_>>())
            })
            .collect();
        let mut ids: Vec<_> = handles
            .into_iter()
            .flat_map(|h| h.join().unwrap())
            .collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 8000);
    }

    #[tokio::test]
    async fn real_dds_client_probes_then_routes_a_response() {
        use crate::channel::ChannelQos;
        let factory = crate::channel::test_support::factory(
            210 + std::process::id() % 10,
            ChannelQos::default(),
        )
        .await;
        let service = format!("unitree_sdk2_rpc_test_{}", std::process::id());
        let incoming = factory
            .subscriber::<Request>(&format!("rt/api/{service}/request"))
            .await
            .unwrap();
        let outgoing = factory
            .publisher::<Response>(&format!("rt/api/{service}/response"))
            .await
            .unwrap();
        // A local test peer validates the complete native DDS/RPC path. This is
        // not a server implementation and never connects to a robot interface.
        let peer = tokio::spawn(async move {
            let mut probes = 0;
            loop {
                let request = tokio::time::timeout(Duration::from_secs(5), incoming.recv())
                    .await
                    .unwrap()
                    .unwrap();
                let api_id = request.header.identity.api_id;
                let mut reply = response(&request);
                if api_id == i64::from(API_NOOP) {
                    probes += 1;
                    assert!(request.parameter.is_empty());
                    reply.header.status.code = 3203;
                } else {
                    assert_eq!(api_id, 1001);
                    assert!(probes > 0);
                    assert_eq!(request.parameter, "你好 DDS");
                    assert_eq!(request.header.policy.priority, 7);
                    assert!(!request.header.policy.noreply);
                    reply.data = "response 世界".into();
                }
                outgoing
                    .write_with_wait(reply, Duration::from_secs(1))
                    .await
                    .unwrap();
                if api_id == 1001 {
                    break;
                }
            }
            incoming.close().await.unwrap();
            outgoing.close().await.unwrap();
        });
        let client = RpcClient::connect(&factory, service, "1.0", [(1001, 7)])
            .await
            .unwrap();
        assert_eq!(
            client.call(1001, "你好 DDS".into()).await.unwrap(),
            "response 世界"
        );
        peer.await.unwrap();
        client.close();
        drop(client);
        tokio::task::yield_now().await;
        factory.close().await.unwrap();
    }
}
