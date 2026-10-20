//! Cross-device motion switcher, using the C++ B2 protocol.

use crate::robots::ClientTransport;
use crate::{Result, rpc::RpcClient};

pub const SERVICE_NAME: &str = "motion_switcher";
pub const API_VERSION: &str = "1.0.0.1";
pub const MOTION_SWITCHER_API_ID_CHECK_MODE: i32 = 1001;
pub const MOTION_SWITCHER_API_ID_SELECT_MODE: i32 = 1002;
pub const MOTION_SWITCHER_API_ID_RELEASE_MODE: i32 = 1003;
pub const MOTION_SWITCHER_API_ID_SET_SILENT: i32 = 1004;
pub const MOTION_SWITCHER_API_ID_GET_SILENT: i32 = 1005;
pub const UT_SWITCH_ERR_PARAMETR: i32 = 7001;
pub const UT_SWITCH_ERR_BUSY: i32 = 7002;
pub const UT_SWITCH_ERR_EVENT: i32 = 7003;
pub const UT_SWITCH_ERR_NAME: i32 = 7004;
pub const UT_SWITCH_ERR_CMD: i32 = 7005;
pub const UT_SWITCH_ERR_EXEC_CHECK: i32 = 7006;
pub const UT_SWITCH_ERR_EXEC_SELECT: i32 = 7007;
pub const UT_SWITCH_ERR_EXEC_RELEASE: i32 = 7008;
pub const UT_SWITCH_ERR_CUSTOMIZE: i32 = 7009;
pub const API_IDS: &[(i32, i32)] = &[
    (MOTION_SWITCHER_API_ID_CHECK_MODE, 0),
    (MOTION_SWITCHER_API_ID_SELECT_MODE, 0),
    (MOTION_SWITCHER_API_ID_RELEASE_MODE, 0),
    (MOTION_SWITCHER_API_ID_SET_SILENT, 0),
    (MOTION_SWITCHER_API_ID_GET_SILENT, 0),
];

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Mode {
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub form: String,
}

/// Typed asynchronous interface to the `motion_switcher` service.
#[derive(Clone)]
pub struct MotionSwitcherClient<T = RpcClient> {
    rpc: T,
}

impl MotionSwitcherClient<RpcClient> {
    /// Connects and registers the service API IDs at the C++ default priority.
    pub async fn connect(factory: &crate::channel::ChannelFactory) -> Result<Self> {
        Ok(Self::new(
            RpcClient::connect(factory, SERVICE_NAME, API_VERSION, API_IDS.iter().copied()).await?,
        ))
    }
}

impl<T: ClientTransport> MotionSwitcherClient<T> {
    pub fn new(rpc: T) -> Self {
        Self { rpc }
    }

    pub fn transport(&self) -> &T {
        &self.rpc
    }

    pub async fn check_mode(&self) -> Result<Mode> {
        crate::robots::response_object(
            &self
                .rpc
                .call(MOTION_SWITCHER_API_ID_CHECK_MODE, String::new())
                .await?,
        )
    }

    pub async fn select_mode(&self, name: &str) -> Result<()> {
        self.rpc
            .call(
                MOTION_SWITCHER_API_ID_SELECT_MODE,
                serde_json::json!({"name": name}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn release_mode(&self) -> Result<()> {
        self.rpc
            .call(MOTION_SWITCHER_API_ID_RELEASE_MODE, String::new())
            .await
            .map(|_| ())
    }

    pub async fn set_silent(&self, silent: bool) -> Result<()> {
        self.rpc
            .call(
                MOTION_SWITCHER_API_ID_SET_SILENT,
                serde_json::json!({"silent": silent}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn get_silent(&self) -> Result<bool> {
        let response = self
            .rpc
            .call(MOTION_SWITCHER_API_ID_GET_SILENT, String::new())
            .await?;
        crate::robots::response_cpp_bool_field(&response, "silent")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::robots::test_support::MockTransport;
    #[tokio::test]
    async fn missing_form_is_empty_and_mode_name_is_preserved() {
        let rpc = MockTransport::default();
        let c = MotionSwitcherClient::new(rpc.clone());
        rpc.respond(Ok(r#"{"name":"normal"}"#.into())).await;
        assert_eq!(c.check_mode().await.unwrap().form, "");
        rpc.assert_request(1001, None, false).await;
        c.select_mode("normal").await.unwrap();
        rpc.assert_request(1002, Some(serde_json::json!({"name":"normal"})), false)
            .await;
    }

    #[tokio::test]
    async fn additional_cpp_wire_contracts() {
        let rpc = MockTransport::default();
        let c = MotionSwitcherClient::new(rpc.clone());
        c.release_mode().await.unwrap();
        rpc.assert_request(1003, None, false).await;
        c.set_silent(true).await.unwrap();
        rpc.assert_request(1004, Some(serde_json::json!({"silent":true})), false)
            .await;
        rpc.respond(Ok(serde_json::json!({"silent":true}).to_string()))
            .await;
        assert!(c.get_silent().await.unwrap());
        rpc.assert_request(1005, None, false).await;
    }

    #[tokio::test]
    async fn boolean_query_accepts_cpp_numeric_truth_values() {
        let rpc = MockTransport::default();
        let client = MotionSwitcherClient::new(rpc.clone());
        for (value, expected) in [("-0.5", true), ("0", false)] {
            rpc.respond(Ok(format!(r#"{{"silent":{value}}}"#))).await;
            assert_eq!(client.get_silent().await.unwrap(), expected);
        }
    }
}
