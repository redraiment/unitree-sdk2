//! G1 agv client. Protocol follows the C++ SDK.

use crate::robots::ClientTransport;
use crate::{Result, rpc::RpcClient};

pub const SERVICE_NAME: &str = "agv";
pub const API_VERSION: &str = "1.0.0.1";
pub const ROBOT_API_ID_AGV_MOVE: i32 = 1001;
pub const ROBOT_API_ID_AGV_HEIGHT_ADJUST: i32 = 1002;
pub const UT_ROBOT_G1_AGV_ERR_NOT_INIT: i32 = 9101;
pub const UT_ROBOT_G1_AGV_ERR_EXEC_MOVE: i32 = 9102;
pub const UT_ROBOT_G1_AGV_ERR_EXEC_HEIGHT_ADJUST: i32 = 9103;
pub const API_IDS: &[(i32, i32)] = &[
    (ROBOT_API_ID_AGV_MOVE, 0),
    (ROBOT_API_ID_AGV_HEIGHT_ADJUST, 0),
];

/// Typed asynchronous interface to the `agv` service.
#[derive(Clone)]
pub struct AgvClient<T = RpcClient> {
    rpc: T,
}

impl AgvClient<RpcClient> {
    /// Connects and registers the service API IDs at the C++ default priority.
    pub async fn connect(factory: &crate::channel::ChannelFactory) -> Result<Self> {
        Ok(Self::new(
            RpcClient::connect(factory, SERVICE_NAME, API_VERSION, API_IDS.iter().copied()).await?,
        ))
    }
}

impl<T: ClientTransport> AgvClient<T> {
    pub fn new(rpc: T) -> Self {
        Self { rpc }
    }

    pub fn transport(&self) -> &T {
        &self.rpc
    }

    pub async fn r#move(&self, vx: f32, vy: f32, vyaw: f32) -> Result<()> {
        self.rpc
            .call(
                ROBOT_API_ID_AGV_MOVE,
                serde_json::json!({"vx": vx, "vy": vy, "vyaw": vyaw}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn height_adjust(&self, vz: f32) -> Result<()> {
        self.rpc
            .call(
                ROBOT_API_ID_AGV_HEIGHT_ADJUST,
                serde_json::json!({"data": vz}).to_string(),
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
    async fn preserves_lateral_component_without_clamping() {
        let rpc = MockTransport::default();
        let c = AgvClient::new(rpc.clone());
        c.r#move(2.0, 0.1, 0.7).await.unwrap();
        rpc.assert_request(
            1001,
            Some(serde_json::json!({"vx":2.0,"vy":0.1_f32,"vyaw":0.7_f32})),
            false,
        )
        .await;
    }

    #[tokio::test]
    async fn additional_cpp_wire_contracts() {
        let rpc = MockTransport::default();
        let c = AgvClient::new(rpc.clone());
        c.height_adjust(-0.5).await.unwrap();
        rpc.assert_request(1002, Some(serde_json::json!({"data":-0.5})), false)
            .await;
    }
}
