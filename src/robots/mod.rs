//! Device clients with typed arguments and asynchronous RPC transports.
//!
//! Enable a device feature to compile its clients. The default transport is
//! [`RpcClient`]; [`ClientTransport`] also supports deterministic tests and custom
//! transports without changing device protocol behavior.

use crate::{Result, rpc::RpcClient};
use std::future::Future;

#[cfg(feature = "a2")]
pub mod a2;
#[cfg(feature = "as2")]
pub mod as2;
#[cfg(feature = "b2")]
pub mod b2;
#[cfg(feature = "g1")]
pub mod g1;
#[cfg(feature = "go2")]
pub mod go2;
#[cfg(feature = "h1")]
pub mod h1;
#[cfg(feature = "h2")]
pub mod h2;
pub mod motion_switcher;
#[cfg(feature = "r1")]
pub mod r1;

/// RPC status and text payload before status-to-error conversion.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CallResponse {
    pub status: i32,
    pub data: String,
}

#[cfg(any(test, feature = "h1", feature = "a2", feature = "as2"))]
impl CallResponse {
    fn into_result(self) -> Result<String> {
        if self.status == 0 {
            Ok(self.data)
        } else {
            Err(crate::Error::Remote(self.status))
        }
    }
}

/// Transport operations needed by the high-level clients.
///
/// `call` turns nonzero SDK status codes into errors. `call_with_status` retains
/// both fields for the C++ clients that parse responses before checking status.
pub trait ClientTransport: Send + Sync {
    fn call_with_status(
        &self,
        api_id: i32,
        parameter: String,
    ) -> impl Future<Output = Result<CallResponse>> + Send;
    fn call(&self, api_id: i32, parameter: String) -> impl Future<Output = Result<String>> + Send;
    fn notify(&self, api_id: i32, parameter: String) -> impl Future<Output = Result<()>> + Send;
    fn call_binary(
        &self,
        api_id: i32,
        parameter: String,
        binary: Vec<u8>,
    ) -> impl Future<Output = Result<Vec<u8>>> + Send;
    fn call_with_binary(
        &self,
        api_id: i32,
        parameter: String,
        binary: Vec<u8>,
    ) -> impl Future<Output = Result<String>> + Send;
    fn notify_with_binary(
        &self,
        api_id: i32,
        parameter: String,
        binary: Vec<u8>,
    ) -> impl Future<Output = Result<()>> + Send;
}

impl ClientTransport for RpcClient {
    async fn call_with_status(&self, api_id: i32, parameter: String) -> Result<CallResponse> {
        let response = self.request_raw(api_id, parameter, Vec::new()).await?;
        Ok(CallResponse {
            status: response.header.status.code,
            data: response.data,
        })
    }
    async fn call(&self, api_id: i32, parameter: String) -> Result<String> {
        RpcClient::call(self, api_id, parameter).await
    }
    async fn notify(&self, api_id: i32, parameter: String) -> Result<()> {
        RpcClient::notify(self, api_id, parameter).await
    }
    async fn call_binary(
        &self,
        api_id: i32,
        parameter: String,
        binary: Vec<u8>,
    ) -> Result<Vec<u8>> {
        RpcClient::call_binary(self, api_id, parameter, binary).await
    }
    async fn call_with_binary(
        &self,
        api_id: i32,
        parameter: String,
        binary: Vec<u8>,
    ) -> Result<String> {
        RpcClient::call_with_binary(self, api_id, parameter, binary).await
    }
    async fn notify_with_binary(
        &self,
        api_id: i32,
        parameter: String,
        binary: Vec<u8>,
    ) -> Result<()> {
        RpcClient::notify_with_binary(self, api_id, parameter, binary).await
    }
}

// H1 getters and A2/AS2 state queries decode even when Call returns an error.
// C++ leaves the output string empty on transport failure, so parsing that empty
// string must happen before deciding which error is returned.
#[cfg(any(feature = "h1", feature = "a2", feature = "as2"))]
fn parse_unconditional_response<T>(
    response: Result<CallResponse>,
    parse: impl FnOnce(&str) -> Result<T>,
) -> Result<T> {
    let data = response
        .as_ref()
        .map(|response| response.data.as_str())
        .unwrap_or("");
    let parsed = parse(data)?;
    response?.into_result()?;
    Ok(parsed)
}

// Serde-derived structs may accept JSON arrays as positional fields; C++
// Jsonize always requires a JSON object before invoking its field decoder.
fn response_object<T: serde::de::DeserializeOwned>(response: &str) -> Result<T> {
    let fields: serde_json::Map<String, serde_json::Value> = serde_json::from_str(response)?;
    Ok(serde_json::from_value(serde_json::Value::Object(fields))?)
}

#[cfg(any(feature = "go2", feature = "b2"))]
fn response_object_field<T: serde::de::DeserializeOwned>(response: &str, key: &str) -> Result<T> {
    let fields: serde_json::Map<String, serde_json::Value> = response_field(response, key)?;
    Ok(serde_json::from_value(serde_json::Value::Object(fields))?)
}

fn response_field<T: serde::de::DeserializeOwned>(response: &str, key: &str) -> Result<T> {
    let mut response: serde_json::Map<String, serde_json::Value> = serde_json::from_str(response)?;
    Ok(serde_json::from_value(
        response
            .get_mut(key)
            .map(serde_json::Value::take)
            .unwrap_or_default(),
    )?)
}

#[cfg(any(
    feature = "go2",
    feature = "b2",
    feature = "a2",
    feature = "as2",
    feature = "g1",
    feature = "h1",
    feature = "h2",
    feature = "r1"
))]
fn response_cpp_i32_field(response: &str, key: &str) -> Result<i32> {
    #[derive(serde::Deserialize)]
    struct Integer(#[serde(deserialize_with = "crate::json::deserialize_cpp_i32")] i32);
    Ok(response_field::<Integer>(response, key)?.0)
}

fn response_cpp_bool_field(response: &str, key: &str) -> Result<bool> {
    #[derive(serde::Deserialize)]
    struct Boolean(#[serde(deserialize_with = "crate::json::deserialize_cpp_bool")] bool);
    Ok(response_field::<Boolean>(response, key)?.0)
}

#[cfg(any(feature = "b2", feature = "h2"))]
fn deserialize_null_default<'de, D, T>(deserializer: D) -> std::result::Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::Deserialize<'de> + Default,
{
    Ok(<Option<T> as serde::Deserialize>::deserialize(deserializer)?.unwrap_or_default())
}

#[cfg(test)]
pub(crate) mod test_support {
    use super::*;
    use std::{collections::VecDeque, sync::Arc};
    use tokio::sync::Mutex;

    #[derive(Debug)]
    pub struct RecordedRequest {
        pub api_id: i32,
        pub parameter: String,
        pub binary: Vec<u8>,
        pub no_reply: bool,
        pub binary_response: bool,
    }

    #[derive(Default)]
    struct State {
        requests: VecDeque<RecordedRequest>,
        responses: VecDeque<Result<CallResponse>>,
        binary_responses: VecDeque<Vec<u8>>,
    }

    #[derive(Clone, Default)]
    pub struct MockTransport(Arc<Mutex<State>>);

    impl MockTransport {
        pub async fn respond(&self, response: Result<String>) {
            self.0
                .lock()
                .await
                .responses
                .push_back(response.map(|data| CallResponse { status: 0, data }));
        }
        pub async fn respond_with_status(&self, status: i32, data: impl Into<String>) {
            self.0.lock().await.responses.push_back(Ok(CallResponse {
                status,
                data: data.into(),
            }));
        }
        #[cfg(any(feature = "go2", feature = "b2"))]
        pub async fn respond_binary(&self, response: Vec<u8>) {
            self.0.lock().await.binary_responses.push_back(response);
        }
        #[cfg(feature = "b2")]
        pub async fn len(&self) -> usize {
            self.0.lock().await.requests.len()
        }
        pub async fn pop(&self) -> RecordedRequest {
            self.0
                .lock()
                .await
                .requests
                .pop_front()
                .expect("request recorded")
        }
        pub async fn assert_request(
            &self,
            api_id: i32,
            parameter: Option<serde_json::Value>,
            no_reply: bool,
        ) {
            let request = self.pop().await;
            assert_eq!(request.api_id, api_id);
            assert_eq!(request.no_reply, no_reply);
            assert!(request.binary.is_empty());
            assert!(!request.binary_response);
            if let Some(expected) = parameter {
                assert_eq!(
                    serde_json::from_str::<serde_json::Value>(&request.parameter).unwrap(),
                    expected
                );
            } else {
                assert!(
                    request.parameter.is_empty(),
                    "expected empty C++ parameter, got {:?}",
                    request.parameter
                );
            }
        }
        async fn record(
            &self,
            api_id: i32,
            parameter: String,
            binary: Vec<u8>,
            no_reply: bool,
            binary_response: bool,
        ) -> Result<CallResponse> {
            let mut state = self.0.lock().await;
            state.requests.push_back(RecordedRequest {
                api_id,
                parameter,
                binary,
                no_reply,
                binary_response,
            });
            state
                .responses
                .pop_front()
                .unwrap_or_else(|| Ok(CallResponse::default()))
        }
    }
    impl ClientTransport for MockTransport {
        async fn call_with_status(&self, api_id: i32, parameter: String) -> Result<CallResponse> {
            self.record(api_id, parameter, Vec::new(), false, false)
                .await
        }
        async fn call(&self, api_id: i32, parameter: String) -> Result<String> {
            self.record(api_id, parameter, Vec::new(), false, false)
                .await?
                .into_result()
        }
        async fn notify(&self, api_id: i32, parameter: String) -> Result<()> {
            self.record(api_id, parameter, Vec::new(), true, false)
                .await?
                .into_result()
                .map(|_| ())
        }
        async fn call_binary(
            &self,
            api_id: i32,
            parameter: String,
            binary: Vec<u8>,
        ) -> Result<Vec<u8>> {
            self.record(api_id, parameter, binary, false, true)
                .await?
                .into_result()?;
            Ok(self
                .0
                .lock()
                .await
                .binary_responses
                .pop_front()
                .unwrap_or_default())
        }
        async fn call_with_binary(
            &self,
            api_id: i32,
            parameter: String,
            binary: Vec<u8>,
        ) -> Result<String> {
            self.record(api_id, parameter, binary, false, false)
                .await?
                .into_result()
        }
        async fn notify_with_binary(
            &self,
            api_id: i32,
            parameter: String,
            binary: Vec<u8>,
        ) -> Result<()> {
            self.record(api_id, parameter, binary, true, false)
                .await?
                .into_result()
                .map(|_| ())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn malformed_and_wrongly_typed_response_fields_are_errors() {
        assert!(response_field::<i32>("broken", "data").is_err());
        assert!(response_field::<i32>(r#"{"data":"1"}"#, "data").is_err());
        assert!(response_field::<i32>("{}", "data").is_err());
        assert_eq!(
            response_field::<i32>(r#"{"data":1,"extra":true}"#, "data").unwrap(),
            1
        );
    }

    #[tokio::test]
    async fn transport_exposes_raw_status_only_when_requested() {
        let transport = test_support::MockTransport::default();
        transport.respond_with_status(7, "payload").await;
        assert_eq!(
            transport
                .call_with_status(1001, String::new())
                .await
                .unwrap(),
            CallResponse {
                status: 7,
                data: "payload".into()
            }
        );
        transport.respond_with_status(7, "payload").await;
        assert!(matches!(
            transport.call(1001, String::new()).await,
            Err(crate::Error::Remote(7))
        ));
    }
}

/// B2-W uses the B2 service contracts supplied by the upstream SDK.
#[cfg(feature = "b2w")]
pub use b2 as b2w;
/// G1-D uses the G1 service contracts supplied by the upstream SDK.
#[cfg(feature = "g1d")]
pub use g1 as g1d;
/// Go2-W uses the Go2 service contracts supplied by the upstream SDK.
#[cfg(feature = "go2w")]
pub use go2 as go2w;
