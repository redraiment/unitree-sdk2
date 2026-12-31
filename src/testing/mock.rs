//! 机器人 RPC 测试替身：记录请求并按序返回预置响应。

// 未启用任何设备 feature 时，仅部分通用测试使用 MockTransport，其余方法与字段在单测中暂未被调用。
#![cfg_attr(
    not(any(
        feature = "go2",
        feature = "b2",
        feature = "g1",
        feature = "h1",
        feature = "h2",
        feature = "r1",
        feature = "a2",
        feature = "as2"
    )),
    allow(dead_code)
)]

use crate::Result;
use crate::robot::CallResponse;
use crate::robot::ClientTransport;
use std::collections::VecDeque;
use std::sync::Arc;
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
