//! H1 loco client. Protocol follows the C++ SDK.

use crate::robots::ClientTransport;
use crate::{Result, rpc::RpcClient};

pub const SERVICE_NAME: &str = "loco";
pub const API_VERSION: &str = "2.0.0.0";
pub const ROBOT_API_ID_LOCO_GET_FSM_ID: i32 = 8001;
pub const ROBOT_API_ID_LOCO_GET_FSM_MODE: i32 = 8002;
pub const ROBOT_API_ID_LOCO_GET_BALANCE_MODE: i32 = 8003;
pub const ROBOT_API_ID_LOCO_GET_SWING_HEIGHT: i32 = 8004;
pub const ROBOT_API_ID_LOCO_GET_STAND_HEIGHT: i32 = 8005;
pub const ROBOT_API_ID_LOCO_GET_PHASE: i32 = 8006;
pub const ROBOT_API_ID_LOCO_SET_FSM_ID: i32 = 8101;
pub const ROBOT_API_ID_LOCO_SET_BALANCE_MODE: i32 = 8102;
pub const ROBOT_API_ID_LOCO_SET_SWING_HEIGHT: i32 = 8103;
pub const ROBOT_API_ID_LOCO_SET_STAND_HEIGHT: i32 = 8104;
pub const ROBOT_API_ID_LOCO_SET_VELOCITY: i32 = 8105;
pub const ROBOT_API_ID_LOCO_SET_PHASE: i32 = 8106;
pub const ROBOT_API_ID_LOCO_SET_ARM_TASK: i32 = 8107;
pub const ROBOT_API_ID_LOCO_ENABLE_ODOM: i32 = 8201;
pub const ROBOT_API_ID_LOCO_DISABLE_ODOM: i32 = 8202;
pub const ROBOT_API_ID_LOCO_GET_ODOM: i32 = 8203;
pub const ROBOT_API_ID_LOCO_SET_TARGET_POSITION: i32 = 8204;
pub const UT_ROBOT_LOCO_ERR_LOCOSTATE_NOT_AVAILABLE: i32 = 8301;
pub const UT_ROBOT_LOCO_ERR_INVALID_FSM_ID: i32 = 8302;
pub const UT_ROBOT_LOCO_ERR_ODOMSTATE_NOT_AVAILABLE: i32 = 8303;
pub const UT_ROBOT_LOCO_ERR_INVALID_TASK_ID: i32 = 8304;
pub const API_IDS: &[(i32, i32)] = &[
    (ROBOT_API_ID_LOCO_GET_FSM_ID, 0),
    (ROBOT_API_ID_LOCO_GET_FSM_MODE, 0),
    (ROBOT_API_ID_LOCO_GET_BALANCE_MODE, 0),
    (ROBOT_API_ID_LOCO_GET_SWING_HEIGHT, 0),
    (ROBOT_API_ID_LOCO_GET_STAND_HEIGHT, 0),
    (ROBOT_API_ID_LOCO_GET_PHASE, 0),
    (ROBOT_API_ID_LOCO_SET_FSM_ID, 0),
    (ROBOT_API_ID_LOCO_SET_BALANCE_MODE, 0),
    (ROBOT_API_ID_LOCO_SET_SWING_HEIGHT, 0),
    (ROBOT_API_ID_LOCO_SET_STAND_HEIGHT, 0),
    (ROBOT_API_ID_LOCO_SET_VELOCITY, 0),
    (ROBOT_API_ID_LOCO_SET_PHASE, 0),
    (ROBOT_API_ID_LOCO_SET_ARM_TASK, 0),
    (ROBOT_API_ID_LOCO_ENABLE_ODOM, 0),
    (ROBOT_API_ID_LOCO_DISABLE_ODOM, 0),
    (ROBOT_API_ID_LOCO_GET_ODOM, 0),
    (ROBOT_API_ID_LOCO_SET_TARGET_POSITION, 0),
];

#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Odometry {
    pub x: f32,
    pub y: f32,
    #[serde(rename = "z")]
    pub yaw: f32,
}

/// Typed asynchronous interface to the `loco` service.
#[derive(Clone)]
pub struct LocoClient<T = RpcClient> {
    rpc: T,
    continuous_move: bool,
    first_shake_hand_stage: bool,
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
            first_shake_hand_stage: true,
        }
    }

    pub fn transport(&self) -> &T {
        &self.rpc
    }

    pub async fn get_fsm_id(&self) -> Result<i32> {
        let response = self
            .rpc
            .call_with_status(ROBOT_API_ID_LOCO_GET_FSM_ID, String::new())
            .await;
        crate::robots::parse_unconditional_response(response, |data| {
            crate::robots::response_cpp_i32_field(data, "data")
        })
    }

    pub async fn get_fsm_mode(&self) -> Result<i32> {
        let response = self
            .rpc
            .call_with_status(ROBOT_API_ID_LOCO_GET_FSM_MODE, String::new())
            .await;
        crate::robots::parse_unconditional_response(response, |data| {
            crate::robots::response_cpp_i32_field(data, "data")
        })
    }

    pub async fn get_balance_mode(&self) -> Result<i32> {
        let response = self
            .rpc
            .call_with_status(ROBOT_API_ID_LOCO_GET_BALANCE_MODE, String::new())
            .await;
        crate::robots::parse_unconditional_response(response, |data| {
            crate::robots::response_cpp_i32_field(data, "data")
        })
    }

    pub async fn get_swing_height(&self) -> Result<f32> {
        let response = self
            .rpc
            .call_with_status(ROBOT_API_ID_LOCO_GET_SWING_HEIGHT, String::new())
            .await;
        crate::robots::parse_unconditional_response(response, |data| {
            crate::robots::response_field(data, "data")
        })
    }

    pub async fn get_stand_height(&self) -> Result<f32> {
        let response = self
            .rpc
            .call_with_status(ROBOT_API_ID_LOCO_GET_STAND_HEIGHT, String::new())
            .await;
        crate::robots::parse_unconditional_response(response, |data| {
            crate::robots::response_field(data, "data")
        })
    }

    pub async fn get_phase(&self) -> Result<Vec<f32>> {
        let response = self
            .rpc
            .call_with_status(ROBOT_API_ID_LOCO_GET_PHASE, String::new())
            .await;
        crate::robots::parse_unconditional_response(response, |data| {
            Ok(
                crate::robots::response_field::<Option<Vec<f32>>>(data, "data")?
                    .unwrap_or_default(),
            )
        })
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

    pub async fn set_balance_mode(&self, balance_mode: i32) -> Result<()> {
        self.rpc
            .call(
                ROBOT_API_ID_LOCO_SET_BALANCE_MODE,
                serde_json::json!({"data": balance_mode}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn set_swing_height(&self, swing_height: f32) -> Result<()> {
        self.rpc
            .call(
                ROBOT_API_ID_LOCO_SET_SWING_HEIGHT,
                serde_json::json!({"data": swing_height}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn set_stand_height(&self, stand_height: f32) -> Result<()> {
        self.rpc
            .call(
                ROBOT_API_ID_LOCO_SET_STAND_HEIGHT,
                serde_json::json!({"data": stand_height}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn set_task_id(&self, task_id: i32) -> Result<()> {
        self.rpc
            .call(
                ROBOT_API_ID_LOCO_SET_ARM_TASK,
                serde_json::json!({"data": task_id}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn set_phase(&self, phase: &[f32]) -> Result<()> {
        self.rpc
            .call(
                ROBOT_API_ID_LOCO_SET_PHASE,
                serde_json::json!({"data": phase}).to_string(),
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
        self.set_fsm_id(204).await
    }

    pub async fn stand_up(&self) -> Result<()> {
        self.set_fsm_id(2).await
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

    /// Uses the C++ uint32 maximum converted to float as the height sentinel.
    pub async fn high_stand(&self) -> Result<()> {
        self.set_stand_height(u32::MAX as f32).await
    }

    pub async fn low_stand(&self) -> Result<()> {
        self.set_stand_height(0.0).await
    }

    pub async fn balance_stand(&self) -> Result<()> {
        self.set_balance_mode(0).await
    }

    pub async fn continuous_gait(&self, enabled: bool) -> Result<()> {
        self.set_balance_mode(i32::from(enabled)).await
    }

    pub async fn wave_hand(&self) -> Result<()> {
        self.set_task_id(0).await
    }

    /// Stages 0/1 explicitly select the phase; all other values alternate, starting with phase 0.
    pub async fn shake_hand(&mut self, stage: i32) -> Result<()> {
        let task_id = match stage {
            0 => {
                self.first_shake_hand_stage = false;
                1
            }
            1 => {
                self.first_shake_hand_stage = true;
                2
            }
            _ => {
                self.first_shake_hand_stage = !self.first_shake_hand_stage;
                if self.first_shake_hand_stage { 2 } else { 1 }
            }
        };
        self.set_task_id(task_id).await
    }

    pub async fn enable_odom(&self) -> Result<()> {
        self.rpc
            .call(ROBOT_API_ID_LOCO_ENABLE_ODOM, String::new())
            .await
            .map(|_| ())
    }

    pub async fn disable_odom(&self) -> Result<()> {
        self.rpc
            .call(ROBOT_API_ID_LOCO_DISABLE_ODOM, String::new())
            .await
            .map(|_| ())
    }

    pub async fn get_odom(&self) -> Result<Odometry> {
        let response = self
            .rpc
            .call_with_status(ROBOT_API_ID_LOCO_GET_ODOM, String::new())
            .await;
        crate::robots::parse_unconditional_response(response, crate::robots::response_object)
    }

    pub async fn set_target_pos(&self, x: f32, y: f32, yaw: f32, relative: bool) -> Result<()> {
        self.rpc
            .call(
                ROBOT_API_ID_LOCO_SET_TARGET_POSITION,
                serde_json::json!({"x": x, "y": y, "yaw": yaw, "relative": relative}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn set_next_foot(&self, foot: bool) -> Result<()> {
        self.set_phase(if foot { &[0.0, 1.0] } else { &[1.0, 0.0] })
            .await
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
            Some(serde_json::json!({"data":204})),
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
    async fn handshake_advances_before_rpc_and_explicit_stages_reset_it() {
        let rpc = MockTransport::default();
        let mut client = LocoClient::new(rpc.clone());
        for (stage, task) in [(-1, 1), (-1, 2), (0, 1), (-1, 2), (1, 2)] {
            client.shake_hand(stage).await.unwrap();
            rpc.assert_request(
                ROBOT_API_ID_LOCO_SET_ARM_TASK,
                Some(serde_json::json!({"data":task})),
                false,
            )
            .await;
        }
        client.high_stand().await.unwrap();
        rpc.assert_request(
            ROBOT_API_ID_LOCO_SET_STAND_HEIGHT,
            Some(serde_json::json!({"data":4294967296.0})),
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
        rpc.assert_request(8001, None, false).await;
        rpc.respond(Ok(serde_json::json!({"data":9}).to_string()))
            .await;
        assert_eq!(c.get_fsm_mode().await.unwrap(), 9);
        rpc.assert_request(8002, None, false).await;
        rpc.respond(Ok(serde_json::json!({"data":1}).to_string()))
            .await;
        assert_eq!(c.get_balance_mode().await.unwrap(), 1);
        rpc.assert_request(8003, None, false).await;
        rpc.respond(Ok(serde_json::json!({"data":0.25}).to_string()))
            .await;
        assert_eq!(c.get_swing_height().await.unwrap(), 0.25);
        rpc.assert_request(8004, None, false).await;
        rpc.respond(Ok(serde_json::json!({"data":1.25}).to_string()))
            .await;
        assert_eq!(c.get_stand_height().await.unwrap(), 1.25);
        rpc.assert_request(8005, None, false).await;
        rpc.respond(Ok(serde_json::json!({"data":[0.0,1.0]}).to_string()))
            .await;
        assert_eq!(c.get_phase().await.unwrap(), vec![0.0, 1.0]);
        rpc.assert_request(8006, None, false).await;
        c.set_fsm_id(-7).await.unwrap();
        rpc.assert_request(8101, Some(serde_json::json!({"data":-7})), false)
            .await;
        c.set_balance_mode(2).await.unwrap();
        rpc.assert_request(8102, Some(serde_json::json!({"data":2})), false)
            .await;
        c.set_swing_height(0.25).await.unwrap();
        rpc.assert_request(8103, Some(serde_json::json!({"data":0.25})), false)
            .await;
        c.set_stand_height(1.25).await.unwrap();
        rpc.assert_request(8104, Some(serde_json::json!({"data":1.25})), false)
            .await;
        c.set_task_id(6).await.unwrap();
        rpc.assert_request(8107, Some(serde_json::json!({"data":6})), false)
            .await;
        c.damp().await.unwrap();
        rpc.assert_request(8101, Some(serde_json::json!({"data":1})), false)
            .await;
        c.stand_up().await.unwrap();
        rpc.assert_request(8101, Some(serde_json::json!({"data":2})), false)
            .await;
        c.zero_torque().await.unwrap();
        rpc.assert_request(8101, Some(serde_json::json!({"data":0})), false)
            .await;
        c.set_velocity(0.25, -0.5, 1.0, 2.5).await.unwrap();
        rpc.assert_request(
            8105,
            Some(serde_json::json!({"velocity":[0.25,-0.5,1.0],"duration":2.5})),
            false,
        )
        .await;
        c.move_with_mode(0.25, -0.5, 1.0, true).await.unwrap();
        rpc.assert_request(
            8105,
            Some(serde_json::json!({"velocity":[0.25,-0.5,1.0],"duration":864000.0})),
            false,
        )
        .await;
        c.low_stand().await.unwrap();
        rpc.assert_request(8104, Some(serde_json::json!({"data":0.0})), false)
            .await;
        c.balance_stand().await.unwrap();
        rpc.assert_request(8102, Some(serde_json::json!({"data":0})), false)
            .await;
        c.continuous_gait(true).await.unwrap();
        rpc.assert_request(8102, Some(serde_json::json!({"data":1})), false)
            .await;
        c.wave_hand().await.unwrap();
        rpc.assert_request(8107, Some(serde_json::json!({"data":0})), false)
            .await;
        c.enable_odom().await.unwrap();
        rpc.assert_request(8201, None, false).await;
        c.disable_odom().await.unwrap();
        rpc.assert_request(8202, None, false).await;
        rpc.respond(Ok(serde_json::json!({"x":1.0,"y":2.0,"z":3.0}).to_string()))
            .await;
        assert_eq!(
            c.get_odom().await.unwrap(),
            Odometry {
                x: 1.0,
                y: 2.0,
                yaw: 3.0
            }
        );
        rpc.assert_request(8203, None, false).await;
        c.set_target_pos(1.0, 2.0, 3.0, false).await.unwrap();
        rpc.assert_request(
            8204,
            Some(serde_json::json!({"x":1.0,"y":2.0,"yaw":3.0,"relative":false})),
            false,
        )
        .await;
        c.set_phase(&[0.25, 0.75]).await.unwrap();
        rpc.assert_request(8106, Some(serde_json::json!({"data":[0.25,0.75]})), false)
            .await;
        c.set_next_foot(true).await.unwrap();
        rpc.assert_request(8106, Some(serde_json::json!({"data":[0.0,1.0]})), false)
            .await;
        c.set_next_foot(false).await.unwrap();
        rpc.assert_request(8106, Some(serde_json::json!({"data":[1.0,0.0]})), false)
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

    #[tokio::test]
    async fn phase_accepts_absent_or_null_vector_in_an_object() {
        let rpc = MockTransport::default();
        let client = LocoClient::new(rpc.clone());
        for data in ["{}", r#"{"data":null}"#] {
            rpc.respond(Ok(data.into())).await;
            assert!(client.get_phase().await.unwrap().is_empty());
        }
        for data in ["null", "[]", "3", ""] {
            rpc.respond(Ok(data.into())).await;
            assert!(matches!(
                client.get_phase().await,
                Err(crate::Error::Json(_))
            ));
        }
    }

    #[tokio::test]
    async fn every_query_preserves_unconditional_cpp_parsing_order() {
        let rpc = MockTransport::default();
        let client = LocoClient::new(rpc.clone());
        macro_rules! check {
            ($method:ident, $data:expr) => {
                rpc.respond_with_status(0, $data).await;
                client.$method().await.unwrap();
                rpc.respond_with_status(7, $data).await;
                assert!(matches!(
                    client.$method().await,
                    Err(crate::Error::Remote(7))
                ));
                rpc.respond_with_status(7, "broken").await;
                assert!(matches!(client.$method().await, Err(crate::Error::Json(_))));
                rpc.respond(Err(crate::Error::Closed)).await;
                assert!(matches!(client.$method().await, Err(crate::Error::Json(_))));
            };
        }
        check!(get_fsm_id, r#"{"data":1}"#);
        check!(get_fsm_mode, r#"{"data":1}"#);
        check!(get_balance_mode, r#"{"data":1}"#);
        check!(get_swing_height, r#"{"data":0.2}"#);
        check!(get_stand_height, r#"{"data":0.8}"#);
        check!(get_phase, r#"{"data":[0,1]}"#);
        check!(get_odom, r#"{"x":1,"y":2,"z":3}"#);
    }
}
