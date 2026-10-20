//! GO2 utrack client. Protocol follows the C++ SDK.

use crate::robots::ClientTransport;
use crate::{Result, rpc::RpcClient};

pub const SERVICE_NAME: &str = "uwbswitch";
pub const API_VERSION: &str = "1.0.0.1";
pub const ROBOT_API_ID_UTRACK_SWITCH_SET: i32 = 1001;
pub const ROBOT_API_ID_UTRACK_SWITCH_GET: i32 = 1002;
pub const ROBOT_API_ID_UTRACK_IS_TRACKING: i32 = 1003;
pub const API_IDS: &[(i32, i32)] = &[
    (ROBOT_API_ID_UTRACK_SWITCH_SET, 0),
    (ROBOT_API_ID_UTRACK_SWITCH_GET, 0),
    (ROBOT_API_ID_UTRACK_IS_TRACKING, 0),
];

/// Typed asynchronous interface to the `uwbswitch` service.
#[derive(Clone)]
pub struct UtrackClient<T = RpcClient> {
    rpc: T,
}

impl UtrackClient<RpcClient> {
    /// Connects and registers the service API IDs at the C++ default priority.
    pub async fn connect(factory: &crate::channel::ChannelFactory) -> Result<Self> {
        Ok(Self::new(
            RpcClient::connect(factory, SERVICE_NAME, API_VERSION, API_IDS.iter().copied()).await?,
        ))
    }
}

impl<T: ClientTransport> UtrackClient<T> {
    pub fn new(rpc: T) -> Self {
        Self { rpc }
    }

    pub fn transport(&self) -> &T {
        &self.rpc
    }

    pub async fn switch_set(&self, enabled: bool) -> Result<()> {
        self.rpc
            .call(
                ROBOT_API_ID_UTRACK_SWITCH_SET,
                serde_json::json!({"enable": i32::from(enabled)}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn switch_get(&self) -> Result<bool> {
        let response = self
            .rpc
            .call(ROBOT_API_ID_UTRACK_SWITCH_GET, String::new())
            .await?;
        let enabled: i32 = crate::robots::response_cpp_i32_field(&response, "enable")?;
        Ok(enabled != 0)
    }

    pub async fn is_tracking(&self) -> Result<bool> {
        let response = self
            .rpc
            .call(ROBOT_API_ID_UTRACK_IS_TRACKING, String::new())
            .await?;
        let enabled: i32 = crate::robots::response_cpp_i32_field(&response, "enable")?;
        Ok(enabled != 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::robots::test_support::MockTransport;
    #[tokio::test]
    async fn enable_is_integer_and_nonzero_decodes_true() {
        let rpc = MockTransport::default();
        let c = UtrackClient::new(rpc.clone());
        c.switch_set(true).await.unwrap();
        rpc.assert_request(1001, Some(serde_json::json!({"enable":1})), false)
            .await;
        rpc.respond(Ok(r#"{"enable":2}"#.into())).await;
        assert!(c.is_tracking().await.unwrap());
        rpc.assert_request(1003, None, false).await;
    }

    #[tokio::test]
    async fn additional_cpp_wire_contracts() {
        let rpc = MockTransport::default();
        let c = UtrackClient::new(rpc.clone());
        rpc.respond(Ok(serde_json::json!({"enable":0}).to_string()))
            .await;
        assert!(!c.switch_get().await.unwrap());
        rpc.assert_request(1002, None, false).await;
    }

    #[tokio::test]
    async fn enable_casts_to_int32_before_boolean_conversion() {
        let rpc = MockTransport::default();
        let client = UtrackClient::new(rpc.clone());
        rpc.respond(Ok(r#"{"enable":0.9}"#.into())).await;
        assert!(!client.switch_get().await.unwrap());
        rpc.respond(Ok(r#"{"enable":4294967297}"#.into())).await;
        assert!(client.is_tracking().await.unwrap());
    }
}
