//! GO2 obstacles avoid client. Protocol follows the C++ SDK.

use crate::robots::ClientTransport;
use crate::{Result, rpc::RpcClient};

pub const SERVICE_NAME: &str = "obstacles_avoid";
pub const API_VERSION: &str = "1.0.0.2";
pub const ROBOT_API_ID_OBSTACLES_AVOID_SWITCH_SET: i32 = 1001;
pub const ROBOT_API_ID_OBSTACLES_AVOID_SWITCH_GET: i32 = 1002;
pub const ROBOT_API_ID_OBSTACLES_AVOID_MOVE: i32 = 1003;
pub const ROBOT_API_ID_OBSTACLES_AVOID_USE_REMOTE_COMMAND_FROM_API: i32 = 1004;
pub const API_IDS: &[(i32, i32)] = &[
    (ROBOT_API_ID_OBSTACLES_AVOID_SWITCH_SET, 0),
    (ROBOT_API_ID_OBSTACLES_AVOID_SWITCH_GET, 0),
    (ROBOT_API_ID_OBSTACLES_AVOID_MOVE, 0),
    (ROBOT_API_ID_OBSTACLES_AVOID_USE_REMOTE_COMMAND_FROM_API, 0),
];

/// Typed asynchronous interface to the `obstacles_avoid` service.
#[derive(Clone)]
pub struct ObstaclesAvoidClient<T = RpcClient> {
    rpc: T,
}

impl ObstaclesAvoidClient<RpcClient> {
    /// Connects and registers the service API IDs at the C++ default priority.
    pub async fn connect(factory: &crate::channel::ChannelFactory) -> Result<Self> {
        Ok(Self::new(
            RpcClient::connect(factory, SERVICE_NAME, API_VERSION, API_IDS.iter().copied()).await?,
        ))
    }
}

impl<T: ClientTransport> ObstaclesAvoidClient<T> {
    pub fn new(rpc: T) -> Self {
        Self { rpc }
    }

    pub fn transport(&self) -> &T {
        &self.rpc
    }

    pub async fn switch_set(&self, enabled: bool) -> Result<()> {
        self.rpc
            .call(
                ROBOT_API_ID_OBSTACLES_AVOID_SWITCH_SET,
                serde_json::json!({"enable": enabled}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn switch_get(&self) -> Result<bool> {
        let response = self
            .rpc
            .call(ROBOT_API_ID_OBSTACLES_AVOID_SWITCH_GET, String::new())
            .await?;
        crate::robots::response_cpp_bool_field(&response, "enable")
    }

    /// Waits for the service reply, matching the C++ implementation.
    pub async fn r#move(&self, x: f32, y: f32, yaw: f32) -> Result<()> {
        self.rpc
            .call(
                ROBOT_API_ID_OBSTACLES_AVOID_MOVE,
                serde_json::json!({"x": x, "y": y, "yaw": yaw, "mode": 0}).to_string(),
            )
            .await
            .map(|_| ())
    }

    /// Waits for the service reply, matching the C++ implementation.
    pub async fn move_to_increment_position(&self, x: f32, y: f32, yaw: f32) -> Result<()> {
        self.rpc
            .call(
                ROBOT_API_ID_OBSTACLES_AVOID_MOVE,
                serde_json::json!({"x": x, "y": y, "yaw": yaw, "mode": 1}).to_string(),
            )
            .await
            .map(|_| ())
    }

    /// Waits for the service reply, matching the C++ implementation.
    pub async fn move_to_absolute_position(&self, x: f32, y: f32, yaw: f32) -> Result<()> {
        self.rpc
            .call(
                ROBOT_API_ID_OBSTACLES_AVOID_MOVE,
                serde_json::json!({"x": x, "y": y, "yaw": yaw, "mode": 2}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn use_remote_command_from_api(&self, enabled: bool) -> Result<()> {
        self.rpc
            .call(
                ROBOT_API_ID_OBSTACLES_AVOID_USE_REMOTE_COMMAND_FROM_API,
                serde_json::json!({"is_remote_commands_from_api": enabled}).to_string(),
            )
            .await
            .map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::robots::test_support::MockTransport;
    #[tokio::test]
    async fn position_modes_and_reply_policy_match_cpp() {
        let rpc = MockTransport::default();
        let c = ObstaclesAvoidClient::new(rpc.clone());
        c.r#move(1., 2., 3.).await.unwrap();
        rpc.assert_request(
            1003,
            Some(serde_json::json!({"x":1.,"y":2.,"yaw":3.,"mode":0})),
            false,
        )
        .await;
        c.move_to_increment_position(1., 2., 3.).await.unwrap();
        rpc.assert_request(
            1003,
            Some(serde_json::json!({"x":1.,"y":2.,"yaw":3.,"mode":1})),
            false,
        )
        .await;
        c.move_to_absolute_position(1., 2., 3.).await.unwrap();
        rpc.assert_request(
            1003,
            Some(serde_json::json!({"x":1.,"y":2.,"yaw":3.,"mode":2})),
            false,
        )
        .await;
    }

    #[tokio::test]
    async fn additional_cpp_wire_contracts() {
        let rpc = MockTransport::default();
        let c = ObstaclesAvoidClient::new(rpc.clone());
        c.switch_set(true).await.unwrap();
        rpc.assert_request(1001, Some(serde_json::json!({"enable":true})), false)
            .await;
        rpc.respond(Ok(serde_json::json!({"enable":true}).to_string()))
            .await;
        assert!(c.switch_get().await.unwrap());
        rpc.assert_request(1002, None, false).await;
        c.use_remote_command_from_api(false).await.unwrap();
        rpc.assert_request(
            1004,
            Some(serde_json::json!({"is_remote_commands_from_api":false})),
            false,
        )
        .await;
    }

    #[tokio::test]
    async fn boolean_query_accepts_cpp_numeric_truth_values() {
        let rpc = MockTransport::default();
        let client = ObstaclesAvoidClient::new(rpc.clone());
        for (value, expected) in [("-0.5", true), ("0", false)] {
            rpc.respond(Ok(format!(r#"{{"enable":{value}}}"#))).await;
            assert_eq!(client.switch_get().await.unwrap(), expected);
        }
    }
}
