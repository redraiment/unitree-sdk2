//! R1 loco client. Protocol follows the C++ SDK.

use crate::robots::ClientTransport;
use crate::{Result, rpc::RpcClient};

pub const SERVICE_NAME: &str = "sport";
pub const API_VERSION: &str = "1.0.0.0";
pub const ROBOT_API_ID_LOCO_GET_FSM_ID: i32 = 7001;
pub const ROBOT_API_ID_LOCO_GET_FSM_MODE: i32 = 7002;
pub const ROBOT_API_ID_LOCO_SET_FSM_ID: i32 = 7101;
pub const ROBOT_API_ID_LOCO_SET_VELOCITY: i32 = 7105;
pub const ROBOT_API_ID_LOCO_SET_SPEED_MODE: i32 = 7107;
pub const UT_ROBOT_LOCO_ERR_LOCOSTATE_NOT_AVAILABLE: i32 = 7301;
pub const UT_ROBOT_LOCO_ERR_SCHEDULER_STATE_NOT_AVAILABLE: i32 = 7301;
pub const UT_ROBOT_LOCO_ERR_INVALID_FSM_ID: i32 = 7302;
pub const UT_ROBOT_LOCO_ERR_INVALID_TASK_ID: i32 = 7303;
pub const UT_ROBOT_LOCO_ERROR_FSM_ID_RETURN_DENIED: i32 = 7304;
pub const API_IDS: &[(i32, i32)] = &[
    (ROBOT_API_ID_LOCO_GET_FSM_ID, 0),
    (ROBOT_API_ID_LOCO_GET_FSM_MODE, 0),
    (ROBOT_API_ID_LOCO_SET_FSM_ID, 0),
    (ROBOT_API_ID_LOCO_SET_VELOCITY, 0),
    (ROBOT_API_ID_LOCO_SET_SPEED_MODE, 0),
];

/// Typed asynchronous interface to the `sport` service.
#[derive(Clone)]
pub struct LocoClient<T = RpcClient> {
    rpc: T,
    continuous_move: bool,
}

impl LocoClient<RpcClient> {
    /// Connects and registers the service API IDs at the C++ default priority.
    pub async fn connect(factory: &crate::channel::ChannelFactory) -> Result<Self> {
        Ok(Self::new(
            RpcClient::connect(factory, SERVICE_NAME, API_VERSION, API_IDS.iter().copied()).await?,
        ))
    }
}

impl<T: ClientTransport> LocoClient<T> {
    pub fn new(rpc: T) -> Self {
        Self {
            rpc,
            continuous_move: false,
        }
    }

    pub fn transport(&self) -> &T {
        &self.rpc
    }

    pub async fn get_fsm_id(&self) -> Result<i32> {
        let response = self
            .rpc
            .call(ROBOT_API_ID_LOCO_GET_FSM_ID, String::new())
            .await?;
        crate::robots::response_cpp_i32_field(&response, "data")
    }

    pub async fn get_fsm_mode(&self) -> Result<i32> {
        let response = self
            .rpc
            .call(ROBOT_API_ID_LOCO_GET_FSM_MODE, String::new())
            .await?;
        crate::robots::response_cpp_i32_field(&response, "data")
    }

    pub async fn set_fsm_id(&self, fsm_id: i32) -> Result<()> {
        self.rpc
            .call(
                ROBOT_API_ID_LOCO_SET_FSM_ID,
                serde_json::json!({"data": fsm_id}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn set_speed_mode(&self, speed_mode: i32) -> Result<()> {
        self.rpc
            .call(
                ROBOT_API_ID_LOCO_SET_SPEED_MODE,
                serde_json::json!({"data": speed_mode}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn set_velocity(&self, vx: f32, vy: f32, omega: f32, duration: f32) -> Result<()> {
        self.rpc
            .call(
                ROBOT_API_ID_LOCO_SET_VELOCITY,
                serde_json::json!({"velocity": [vx, vy, omega], "duration": duration}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn damp(&self) -> Result<()> {
        self.set_fsm_id(1).await
    }

    pub async fn start(&self) -> Result<()> {
        self.set_fsm_id(811).await
    }

    pub async fn stand_up(&self) -> Result<()> {
        self.set_fsm_id(4).await
    }

    pub async fn zero_torque(&self) -> Result<()> {
        self.set_fsm_id(0).await
    }

    pub async fn stop_move(&self) -> Result<()> {
        self.set_velocity(0.0, 0.0, 0.0, 1.0).await
    }

    pub async fn move_with_mode(
        &self,
        vx: f32,
        vy: f32,
        vyaw: f32,
        continuous_move: bool,
    ) -> Result<()> {
        self.set_velocity(vx, vy, vyaw, if continuous_move { 864000.0 } else { 1.0 })
            .await
    }

    pub async fn r#move(&self, vx: f32, vy: f32, vyaw: f32) -> Result<()> {
        self.move_with_mode(vx, vy, vyaw, self.continuous_move)
            .await
    }

    /// Changes the duration used by subsequent `move` calls; performs no IO.
    pub fn switch_move_mode(&mut self, continuous_move: bool) {
        self.continuous_move = continuous_move;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::robots::test_support::MockTransport;
    #[tokio::test]
    async fn device_fsm_and_move_duration_match_cpp() {
        let rpc = MockTransport::default();
        let mut client = LocoClient::new(rpc.clone());
        client.start().await.unwrap();
        rpc.assert_request(
            ROBOT_API_ID_LOCO_SET_FSM_ID,
            Some(serde_json::json!({"data":811})),
            false,
        )
        .await;
        client.r#move(1.0, 2.0, 3.0).await.unwrap();
        rpc.assert_request(
            ROBOT_API_ID_LOCO_SET_VELOCITY,
            Some(serde_json::json!({"velocity":[1.0,2.0,3.0],"duration":1.0})),
            false,
        )
        .await;
        client.switch_move_mode(true);
        client.r#move(1.0, 2.0, 3.0).await.unwrap();
        rpc.assert_request(
            ROBOT_API_ID_LOCO_SET_VELOCITY,
            Some(serde_json::json!({"velocity":[1.0,2.0,3.0],"duration":864000.0})),
            false,
        )
        .await;
        client.stop_move().await.unwrap();
        rpc.assert_request(
            ROBOT_API_ID_LOCO_SET_VELOCITY,
            Some(serde_json::json!({"velocity":[0.0,0.0,0.0],"duration":1.0})),
            false,
        )
        .await;
    }

    #[tokio::test]
    async fn additional_cpp_wire_contracts() {
        let rpc = MockTransport::default();
        let c = LocoClient::new(rpc.clone());
        rpc.respond(Ok(serde_json::json!({"data":-7}).to_string()))
            .await;
        assert_eq!(c.get_fsm_id().await.unwrap(), -7);
        rpc.assert_request(7001, None, false).await;
        rpc.respond(Ok(serde_json::json!({"data":9}).to_string()))
            .await;
        assert_eq!(c.get_fsm_mode().await.unwrap(), 9);
        rpc.assert_request(7002, None, false).await;
        c.set_fsm_id(-7).await.unwrap();
        rpc.assert_request(7101, Some(serde_json::json!({"data":-7})), false)
            .await;
        c.set_speed_mode(2).await.unwrap();
        rpc.assert_request(7107, Some(serde_json::json!({"data":2})), false)
            .await;
        c.damp().await.unwrap();
        rpc.assert_request(7101, Some(serde_json::json!({"data":1})), false)
            .await;
        c.stand_up().await.unwrap();
        rpc.assert_request(7101, Some(serde_json::json!({"data":4})), false)
            .await;
        c.zero_torque().await.unwrap();
        rpc.assert_request(7101, Some(serde_json::json!({"data":0})), false)
            .await;
        c.set_velocity(0.25, -0.5, 1.0, 2.5).await.unwrap();
        rpc.assert_request(
            7105,
            Some(serde_json::json!({"velocity":[0.25,-0.5,1.0],"duration":2.5})),
            false,
        )
        .await;
        c.move_with_mode(0.25, -0.5, 1.0, true).await.unwrap();
        rpc.assert_request(
            7105,
            Some(serde_json::json!({"velocity":[0.25,-0.5,1.0],"duration":864000.0})),
            false,
        )
        .await;
    }

    #[tokio::test]
    async fn fsm_queries_apply_cpp_integer_casts() {
        let rpc = MockTransport::default();
        let client = LocoClient::new(rpc.clone());
        rpc.respond(Ok(r#"{"data":-2.75}"#.into())).await;
        assert_eq!(client.get_fsm_id().await.unwrap(), -2);
        rpc.respond(Ok(r#"{"data":4294967297}"#.into())).await;
        assert_eq!(client.get_fsm_mode().await.unwrap(), 1);
    }
}
