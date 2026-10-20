//! Client-side lease acquisition and renewal. No RPC server is implemented.

use super::{API_LEASE_APPLY, API_LEASE_RENEWAL, DEFAULT_TIMEOUT, RpcClient};
use crate::{Error, Result, channel::ChannelFactory};
use serde::{Deserialize, Serialize};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};
use tokio::{sync::watch, task::JoinHandle};

/// The server's lease term is expressed in microseconds, including on the wire.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeaseContext {
    #[serde(deserialize_with = "crate::json::deserialize_cpp_i64")]
    pub id: i64,
    #[serde(deserialize_with = "crate::json::deserialize_cpp_i64")]
    pub term: i64,
}
impl Default for LeaseContext {
    fn default() -> Self {
        Self {
            id: 0,
            term: 1_000_000,
        }
    }
}
impl LeaseContext {
    pub fn is_valid(self) -> bool {
        self.id != 0
    }
    /// The C++ client renews after 30% of the term, truncating to microseconds.
    pub fn renewal_delay(self) -> Duration {
        let term = if self.is_valid() && self.term > 0 {
            self.term
        } else {
            1_000_000
        };
        Duration::from_micros((term as f64 * 0.3) as u64)
    }
}

struct LeaseInner {
    state: watch::Receiver<LeaseContext>,
    closed: AtomicBool,
    task: JoinHandle<()>,
}
impl Drop for LeaseInner {
    fn drop(&mut self) {
        self.task.abort();
    }
}

/// Renews until explicitly closed or the last clone is dropped.
#[derive(Clone)]
pub struct LeaseClient(Arc<LeaseInner>);
impl LeaseClient {
    /// `context_name` identifies the owner; upstream uses `hostname/service/pid`.
    /// Accepting it explicitly avoids global hostname configuration and lets
    /// applications distinguish multiple controllers within a process.
    pub async fn connect(
        factory: &ChannelFactory,
        service: &str,
        context_name: impl Into<String>,
    ) -> Result<Self> {
        // LeaseClient inherits ClientBase upstream, so it does not issue Noop.
        let rpc = RpcClient::connect_base(
            factory,
            format!("{service}_lease"),
            "",
            [(API_LEASE_APPLY, 0), (API_LEASE_RENEWAL, 0)],
        )
        .await?;
        Ok(Self::start(rpc, context_name))
    }
    /// Start renewal using an existing lease-service transport.
    pub fn start(rpc: RpcClient, context_name: impl Into<String>) -> Self {
        let name = context_name.into();
        let (sender, state) = watch::channel(LeaseContext::default());
        let task = tokio::spawn(async move {
            let mut context = LeaseContext::default();
            loop {
                if let Ok(updated) = step(&rpc, &name, context).await {
                    context = updated;
                    sender.send_replace(context);
                }
                tokio::time::sleep(context.renewal_delay()).await;
            }
        });
        Self(Arc::new(LeaseInner {
            state,
            closed: AtomicBool::new(false),
            task,
        }))
    }
    pub fn context(&self) -> LeaseContext {
        *self.0.state.borrow()
    }
    pub fn id(&self) -> i64 {
        self.context().id
    }
    pub fn applied(&self) -> bool {
        !self.0.closed.load(Ordering::Acquire) && self.context().is_valid()
    }
    pub async fn wait_applied(&self) -> Result<()> {
        let mut state = self.0.state.clone();
        loop {
            if self.0.closed.load(Ordering::Acquire) {
                return Err(Error::Closed);
            }
            if state.borrow_and_update().is_valid() {
                return Ok(());
            }
            state.changed().await.map_err(|_| Error::Closed)?;
        }
    }
    pub fn close(&self) {
        self.0.closed.store(true, Ordering::Release);
        self.0.task.abort();
    }
}

async fn step(rpc: &RpcClient, name: &str, context: LeaseContext) -> Result<LeaseContext> {
    if !context.is_valid() {
        let parameter = serde_json::to_string(&serde_json::json!({"name": name}))?;
        let response = rpc
            .request_with_policy(
                API_LEASE_APPLY,
                parameter,
                Vec::new(),
                0,
                0,
                DEFAULT_TIMEOUT,
            )
            .await?;
        // ApplyLeaseData inherits Jsonize and requires a JSON object. Serde's
        // default struct decoder would also accept a positional JSON array.
        let fields: serde_json::Map<String, serde_json::Value> =
            serde_json::from_str(&response.data)?;
        Ok(serde_json::from_value(serde_json::Value::Object(fields))?)
    } else {
        // C++ sends an empty string here; Python sends "{}".
        match rpc
            .request_with_policy(
                API_LEASE_RENEWAL,
                String::new(),
                Vec::new(),
                0,
                context.id,
                DEFAULT_TIMEOUT,
            )
            .await
        {
            Ok(_) => Ok(context),
            Err(Error::Remote(3206)) => Ok(LeaseContext::default()),
            Err(error) => Err(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{client_pair, response};
    use super::*;

    #[test]
    fn term_units_and_fallback_match_cpp() {
        assert_eq!(
            LeaseContext::default().renewal_delay(),
            Duration::from_millis(300)
        );
        assert_eq!(
            LeaseContext {
                id: 8,
                term: 2_000_003
            }
            .renewal_delay(),
            Duration::from_micros(600_000)
        );
        assert_eq!(
            LeaseContext { id: 8, term: -1 }.renewal_delay(),
            Duration::from_millis(300)
        );
        let wire = serde_json::from_str::<LeaseContext>(r#"{"id":8,"term":1000000}"#).unwrap();
        assert_eq!(wire.term, 1_000_000);
    }

    #[test]
    fn response_numeric_conversions_match_cpp_any_number_cast() {
        let fractional: LeaseContext =
            serde_json::from_str(r#"{"id":8.75,"term":1000000.875}"#).unwrap();
        assert_eq!(
            fractional,
            LeaseContext {
                id: 8,
                term: 1_000_000
            }
        );
        let unsigned: LeaseContext =
            serde_json::from_str(r#"{"id":18446744073709551615,"term":-1.75}"#).unwrap();
        assert_eq!(unsigned, LeaseContext { id: -1, term: -1 });
        for invalid in [
            r#"{"id":"8","term":1000000}"#,
            r#"{"id":true,"term":1000000}"#,
        ] {
            assert!(serde_json::from_str::<LeaseContext>(invalid).is_err());
        }
    }

    #[tokio::test]
    async fn apply_and_renew_preserve_wire_contract() {
        let (rpc, dispatcher, mut requests) = client_pair();
        let worker = tokio::spawn(async move {
            let applied = step(&rpc, "host/sport/123", LeaseContext::default())
                .await
                .unwrap();
            assert_eq!(
                applied,
                LeaseContext {
                    id: 42,
                    term: 2_000_000
                }
            );
            step(&rpc, "host/sport/123", applied).await.unwrap()
        });
        let request = requests.recv().await.unwrap();
        assert_eq!(request.header.identity.api_id, 101);
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&request.parameter).unwrap()["name"],
            "host/sport/123"
        );
        assert_eq!(request.header.lease.id, 0);
        let mut reply = response(&request);
        reply.data = r#"{"id":42,"term":2000000}"#.into();
        dispatcher.dispatch(reply);
        let request = requests.recv().await.unwrap();
        assert_eq!(request.header.identity.api_id, 102);
        assert_eq!(request.header.lease.id, 42);
        assert!(request.parameter.is_empty());
        let mut reply = response(&request);
        reply.header.status.code = 3206;
        dispatcher.dispatch(reply);
        assert_eq!(worker.await.unwrap(), LeaseContext::default());
    }

    #[tokio::test]
    async fn renewal_other_failure_preserves_context_for_next_attempt() {
        let (rpc, dispatcher, mut requests) = client_pair();
        let worker =
            tokio::spawn(
                async move { step(&rpc, "owner", LeaseContext { id: 4, term: 10 }).await },
            );
        let request = requests.recv().await.unwrap();
        let mut reply = response(&request);
        reply.header.status.code = 3205;
        dispatcher.dispatch(reply);
        assert!(matches!(worker.await.unwrap(), Err(Error::Remote(3205))));
    }

    #[tokio::test]
    async fn apply_requires_a_json_object_even_for_valid_positional_fields() {
        for data in ["[42,1000000]", "null", "", r#"{"id":42}"#] {
            let (rpc, dispatcher, mut requests) = client_pair();
            let worker =
                tokio::spawn(async move { step(&rpc, "owner", LeaseContext::default()).await });
            let request = requests.recv().await.unwrap();
            let mut reply = response(&request);
            reply.data = data.into();
            dispatcher.dispatch(reply);
            assert!(
                matches!(worker.await.unwrap(), Err(Error::Json(_))),
                "{data}"
            );
        }
    }

    #[tokio::test]
    async fn closing_lease_wakes_waiter_and_removes_inflight_request() {
        let (rpc, _, mut requests) = client_pair();
        let pending = rpc.inner.pending.clone();
        let lease = LeaseClient::start(rpc, "owner");
        requests.recv().await.unwrap();
        let clone = lease.clone();
        let waiter = tokio::spawn(async move { clone.wait_applied().await });
        lease.close();
        assert!(matches!(waiter.await.unwrap(), Err(Error::Closed)));
        tokio::task::yield_now().await;
        assert!(pending.entries().is_empty());
    }
}
