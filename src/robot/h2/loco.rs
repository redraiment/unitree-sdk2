//! H2 运动控制客户端。协议遵循 C++ SDK。

use crate::Result;
use crate::protocol::rpc::RpcClient;
use crate::robot::ClientTransport;

pub const SERVICE_NAME: &str = "sport";
pub const API_VERSION: &str = "1.0.0.0";
pub const ROBOT_API_ID_LOCO_GET_FSM_ID: i32 = 7001;
pub const ROBOT_API_ID_LOCO_GET_FSM_MODE: i32 = 7002;
pub const ROBOT_API_ID_LOCO_GET_BALANCE_MODE: i32 = 7003;
pub const ROBOT_API_ID_LOCO_GET_SWING_HEIGHT: i32 = 7004;
pub const ROBOT_API_ID_LOCO_GET_STAND_HEIGHT: i32 = 7005;
pub const ROBOT_API_ID_LOCO_GET_PHASE: i32 = 7006;
pub const ROBOT_API_ID_LOCO_GET_ARM_SDK_STATUS: i32 = 7007;
pub const ROBOT_API_ID_LOCO_GET_AVAILABLE_FSM_IDS: i32 = 7008;
pub const ROBOT_API_ID_LOCO_SET_FSM_ID: i32 = 7101;
pub const ROBOT_API_ID_LOCO_SET_BALANCE_MODE: i32 = 7102;
pub const ROBOT_API_ID_LOCO_SET_SWING_HEIGHT: i32 = 7103;
pub const ROBOT_API_ID_LOCO_SET_STAND_HEIGHT: i32 = 7104;
pub const ROBOT_API_ID_LOCO_SET_VELOCITY: i32 = 7105;
pub const ROBOT_API_ID_LOCO_SET_ARM_TASK: i32 = 7106;
pub const ROBOT_API_ID_LOCO_SET_SPEED_MODE: i32 = 7107;
pub const ROBOT_API_ID_LOCO_SET_PUNCH_API: i32 = 7108;
pub const ROBOT_API_ID_LOCO_SET_ARM_SDK_STATUS: i32 = 7109;
pub const UT_ROBOT_LOCO_ERR_LOCOSTATE_NOT_AVAILABLE: i32 = 7301;
pub const UT_ROBOT_LOCO_ERR_SCHEDULER_STATE_NOT_AVAILABLE: i32 = 7301;
pub const UT_ROBOT_LOCO_ERR_INVALID_FSM_ID: i32 = 7302;
pub const UT_ROBOT_LOCO_ERR_INVALID_TASK_ID: i32 = 7303;
pub const API_IDS: &[(i32, i32)] = &[
    (ROBOT_API_ID_LOCO_GET_FSM_ID, 0),
    (ROBOT_API_ID_LOCO_GET_FSM_MODE, 0),
    (ROBOT_API_ID_LOCO_GET_BALANCE_MODE, 0),
    (ROBOT_API_ID_LOCO_GET_SWING_HEIGHT, 0),
    (ROBOT_API_ID_LOCO_GET_STAND_HEIGHT, 0),
    (ROBOT_API_ID_LOCO_GET_PHASE, 0),
    (ROBOT_API_ID_LOCO_GET_ARM_SDK_STATUS, 0),
    (ROBOT_API_ID_LOCO_GET_AVAILABLE_FSM_IDS, 0),
    (ROBOT_API_ID_LOCO_SET_FSM_ID, 0),
    (ROBOT_API_ID_LOCO_SET_BALANCE_MODE, 0),
    (ROBOT_API_ID_LOCO_SET_SWING_HEIGHT, 0),
    (ROBOT_API_ID_LOCO_SET_STAND_HEIGHT, 0),
    (ROBOT_API_ID_LOCO_SET_VELOCITY, 0),
    (ROBOT_API_ID_LOCO_SET_ARM_TASK, 0),
    (ROBOT_API_ID_LOCO_SET_SPEED_MODE, 0),
    (ROBOT_API_ID_LOCO_SET_PUNCH_API, 0),
    (ROBOT_API_ID_LOCO_SET_ARM_SDK_STATUS, 0),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FsmIdInfo {
    pub id: i32,
    pub name: String,
}

/// `sport` 服务的类型化异步接口。
#[derive(Clone)]
pub struct LocoClient<T = RpcClient> {
    rpc: T,
    continuous_move: bool,
    first_shake_hand_stage: bool,
}

impl LocoClient<RpcClient> {
    /// 以 C++ 默认优先级连接并注册服务 API ID。
    pub async fn connect(factory: &crate::transport::ChannelFactory) -> Result<Self> {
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
            .call(ROBOT_API_ID_LOCO_GET_FSM_ID, String::new())
            .await?;
        crate::robot::response_cpp_i32_field(&response, "data")
    }

    pub async fn get_fsm_mode(&self) -> Result<i32> {
        let response = self
            .rpc
            .call(ROBOT_API_ID_LOCO_GET_FSM_MODE, String::new())
            .await?;
        crate::robot::response_cpp_i32_field(&response, "data")
    }

    pub async fn get_balance_mode(&self) -> Result<i32> {
        let response = self
            .rpc
            .call(ROBOT_API_ID_LOCO_GET_BALANCE_MODE, String::new())
            .await?;
        crate::robot::response_cpp_i32_field(&response, "data")
    }

    pub async fn get_swing_height(&self) -> Result<f32> {
        let response = self
            .rpc
            .call(ROBOT_API_ID_LOCO_GET_SWING_HEIGHT, String::new())
            .await?;
        crate::robot::response_field(&response, "data")
    }

    pub async fn get_stand_height(&self) -> Result<f32> {
        let response = self
            .rpc
            .call(ROBOT_API_ID_LOCO_GET_STAND_HEIGHT, String::new())
            .await?;
        crate::robot::response_field(&response, "data")
    }

    pub async fn get_phase(&self) -> Result<Vec<f32>> {
        let response = self
            .rpc
            .call(ROBOT_API_ID_LOCO_GET_PHASE, String::new())
            .await?;
        Ok(
            crate::robot::response_field::<Option<Vec<f32>>>(&response, "data")?
                .unwrap_or_default(),
        )
    }

    pub async fn get_arm_sdk_status(&self) -> Result<bool> {
        let response = self
            .rpc
            .call(ROBOT_API_ID_LOCO_GET_ARM_SDK_STATUS, String::new())
            .await?;
        crate::robot::response_cpp_bool_field(&response, "data")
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

    pub async fn set_speed_mode(&self, speed_mode: i32) -> Result<()> {
        self.rpc
            .call(
                ROBOT_API_ID_LOCO_SET_SPEED_MODE,
                serde_json::json!({"data": speed_mode}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn set_arm_sdk_status(&self, enabled: bool) -> Result<()> {
        self.rpc
            .call(
                ROBOT_API_ID_LOCO_SET_ARM_SDK_STATUS,
                serde_json::json!({"data": enabled}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn set_punch_api(&self, punch_api: &[f32]) -> Result<()> {
        self.rpc
            .call(
                ROBOT_API_ID_LOCO_SET_PUNCH_API,
                serde_json::json!({"data": punch_api}).to_string(),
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
        self.set_fsm_id(601).await
    }

    pub async fn stand_up(&self) -> Result<()> {
        self.set_fsm_id(4).await
    }

    pub async fn zero_torque(&self) -> Result<()> {
        self.set_fsm_id(0).await
    }

    pub async fn squat(&self) -> Result<()> {
        self.set_fsm_id(2).await
    }

    pub async fn sit(&self) -> Result<()> {
        self.set_fsm_id(3).await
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

    /// 修改后续 `move` 调用使用的时长；不执行 I/O。
    pub fn switch_move_mode(&mut self, continuous_move: bool) {
        self.continuous_move = continuous_move;
    }

    /// 使用 C++ uint32 最大值转换为浮点数后的值作为高度哨兵值。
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

    pub async fn wave_hand(&self, turn: bool) -> Result<()> {
        self.set_task_id(i32::from(turn)).await
    }

    /// 阶段 0/1 显式选择对应阶段；其他值从阶段 0 开始交替切换。
    pub async fn shake_hand(&mut self, stage: i32) -> Result<()> {
        let task_id = match stage {
            0 => {
                self.first_shake_hand_stage = false;
                2
            }
            1 => {
                self.first_shake_hand_stage = true;
                3
            }
            _ => {
                self.first_shake_hand_stage = !self.first_shake_hand_stage;
                if self.first_shake_hand_stage { 3 } else { 2 }
            }
        };
        self.set_task_id(task_id).await
    }

    pub async fn get_available_fsm_ids(&self) -> Result<Vec<FsmIdInfo>> {
        #[derive(serde::Deserialize)]
        struct Integer(
            #[serde(deserialize_with = "crate::runtime::codec::deserialize_cpp_i32")] i32,
        );
        #[derive(Default, serde::Deserialize)]
        struct Response {
            #[serde(
                default,
                deserialize_with = "crate::runtime::codec::deserialize_null_default"
            )]
            ids: Vec<Integer>,
            #[serde(
                default,
                deserialize_with = "crate::runtime::codec::deserialize_null_default"
            )]
            names: Vec<String>,
        }
        let response = crate::robot::response_object::<Response>(
            &self
                .rpc
                .call(ROBOT_API_ID_LOCO_GET_AVAILABLE_FSM_IDS, String::new())
                .await?,
        )?;
        // 服务器返回的两个向量长度不等时，C++ 在较短向量结束处停止。
        Ok(response
            .ids
            .into_iter()
            .zip(response.names)
            .map(|(id, name)| FsmIdInfo { id: id.0, name })
            .collect())
    }

    pub async fn enable_arm_sdk(&self) -> Result<()> {
        self.set_arm_sdk_status(true).await
    }

    pub async fn disable_arm_sdk(&self) -> Result<()> {
        self.set_arm_sdk_status(false).await
    }
}

#[cfg(test)]
mod tests {
    use super::FsmIdInfo;
    use super::LocoClient;
    use super::ROBOT_API_ID_LOCO_SET_ARM_TASK;
    use super::ROBOT_API_ID_LOCO_SET_FSM_ID;
    use super::ROBOT_API_ID_LOCO_SET_STAND_HEIGHT;
    use super::ROBOT_API_ID_LOCO_SET_VELOCITY;
    use crate::robot::test_support::MockTransport;
    #[tokio::test]
    async fn device_fsm_and_move_duration_match_cpp() {
        let rpc = MockTransport::default();
        let mut client = LocoClient::new(rpc.clone());
        client.start().await.unwrap();
        rpc.assert_request(
            ROBOT_API_ID_LOCO_SET_FSM_ID,
            Some(serde_json::json!({"data":601})),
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
        for (stage, task) in [(-1, 2), (-1, 3), (0, 2), (-1, 3), (1, 3)] {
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
        rpc.assert_request(7001, None, false).await;
        rpc.respond(Ok(serde_json::json!({"data":9}).to_string()))
            .await;
        assert_eq!(c.get_fsm_mode().await.unwrap(), 9);
        rpc.assert_request(7002, None, false).await;
        rpc.respond(Ok(serde_json::json!({"data":1}).to_string()))
            .await;
        assert_eq!(c.get_balance_mode().await.unwrap(), 1);
        rpc.assert_request(7003, None, false).await;
        rpc.respond(Ok(serde_json::json!({"data":0.25}).to_string()))
            .await;
        assert_eq!(c.get_swing_height().await.unwrap(), 0.25);
        rpc.assert_request(7004, None, false).await;
        rpc.respond(Ok(serde_json::json!({"data":1.25}).to_string()))
            .await;
        assert_eq!(c.get_stand_height().await.unwrap(), 1.25);
        rpc.assert_request(7005, None, false).await;
        rpc.respond(Ok(serde_json::json!({"data":[0.0,1.0]}).to_string()))
            .await;
        assert_eq!(c.get_phase().await.unwrap(), vec![0.0, 1.0]);
        rpc.assert_request(7006, None, false).await;
        c.set_fsm_id(-7).await.unwrap();
        rpc.assert_request(7101, Some(serde_json::json!({"data":-7})), false)
            .await;
        c.set_balance_mode(2).await.unwrap();
        rpc.assert_request(7102, Some(serde_json::json!({"data":2})), false)
            .await;
        c.set_swing_height(0.25).await.unwrap();
        rpc.assert_request(7103, Some(serde_json::json!({"data":0.25})), false)
            .await;
        c.set_stand_height(1.25).await.unwrap();
        rpc.assert_request(7104, Some(serde_json::json!({"data":1.25})), false)
            .await;
        c.set_task_id(6).await.unwrap();
        rpc.assert_request(7106, Some(serde_json::json!({"data":6})), false)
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
        c.squat().await.unwrap();
        rpc.assert_request(7101, Some(serde_json::json!({"data":2})), false)
            .await;
        c.sit().await.unwrap();
        rpc.assert_request(7101, Some(serde_json::json!({"data":3})), false)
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
        c.low_stand().await.unwrap();
        rpc.assert_request(7104, Some(serde_json::json!({"data":0.0})), false)
            .await;
        c.balance_stand().await.unwrap();
        rpc.assert_request(7102, Some(serde_json::json!({"data":0})), false)
            .await;
        c.continuous_gait(true).await.unwrap();
        rpc.assert_request(7102, Some(serde_json::json!({"data":1})), false)
            .await;
        c.wave_hand(true).await.unwrap();
        rpc.assert_request(7106, Some(serde_json::json!({"data":1})), false)
            .await;
        rpc.respond(Ok(serde_json::json!({"data":true}).to_string()))
            .await;
        assert!(c.get_arm_sdk_status().await.unwrap());
        rpc.assert_request(7007, None, false).await;
        c.set_arm_sdk_status(false).await.unwrap();
        rpc.assert_request(7109, Some(serde_json::json!({"data":false})), false)
            .await;
        c.enable_arm_sdk().await.unwrap();
        rpc.assert_request(7109, Some(serde_json::json!({"data":true})), false)
            .await;
        c.disable_arm_sdk().await.unwrap();
        rpc.assert_request(7109, Some(serde_json::json!({"data":false})), false)
            .await;
        c.set_punch_api(&[1.0, 2.0]).await.unwrap();
        rpc.assert_request(7108, Some(serde_json::json!({"data":[1.0,2.0]})), false)
            .await;
        rpc.respond(Ok(
            serde_json::json!({"ids":[1,2,3],"names":["a","b"]}).to_string()
        ))
        .await;
        assert_eq!(
            c.get_available_fsm_ids().await.unwrap(),
            vec![
                FsmIdInfo {
                    id: 1,
                    name: "a".into()
                },
                FsmIdInfo {
                    id: 2,
                    name: "b".into()
                }
            ]
        );
        rpc.assert_request(7008, None, false).await;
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
    async fn available_ids_cast_numbers_and_allow_empty_vectors() {
        let rpc = MockTransport::default();
        let client = LocoClient::new(rpc.clone());
        rpc.respond(Ok(
            r#"{"ids":[1.9,4294967297],"names":["one","wrapped"]}"#.into()
        ))
        .await;
        let ids = client.get_available_fsm_ids().await.unwrap();
        assert_eq!(ids.iter().map(|info| info.id).collect::<Vec<_>>(), [1, 1]);
        for data in ["{}", r#"{"ids":null,"names":["unused"]}"#, r#"{"ids":[1]}"#] {
            rpc.respond(Ok(data.into())).await;
            assert!(client.get_available_fsm_ids().await.unwrap().is_empty());
        }
        for data in ["null", "[[],[]]"] {
            rpc.respond(Ok(data.into())).await;
            assert!(matches!(
                client.get_available_fsm_ids().await,
                Err(crate::Error::Json(_))
            ));
        }
        rpc.respond(Ok(r#"{"data":-0.5}"#.into())).await;
        assert!(client.get_arm_sdk_status().await.unwrap());
    }
}
