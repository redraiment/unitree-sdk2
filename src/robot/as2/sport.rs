//! AS2 运动客户端。协议遵循 C++ SDK。

use crate::Result;
use crate::protocol::rpc::RpcClient;
use crate::robot::ClientTransport;

pub const SERVICE_NAME: &str = "sport";
pub const API_VERSION: &str = "1.0.0.1";
pub const ROBOT_SPORT_API_ID_DAMP: i32 = 1001;
pub const ROBOT_SPORT_API_ID_BALANCESTAND: i32 = 1002;
pub const ROBOT_SPORT_API_ID_STOPMOVE: i32 = 1003;
pub const ROBOT_SPORT_API_ID_STANDUP: i32 = 1004;
pub const ROBOT_SPORT_API_ID_STANDDOWN: i32 = 1005;
pub const ROBOT_SPORT_API_ID_RECOVERYSTAND: i32 = 1006;
pub const ROBOT_SPORT_API_ID_EULER: i32 = 1007;
pub const ROBOT_SPORT_API_ID_MOVE: i32 = 1008;
pub const ROBOT_SPORT_API_ID_BODYPOSITION: i32 = 1009;
pub const ROBOT_SPORT_API_ID_SWITCHGAIT: i32 = 1011;
pub const ROBOT_SPORT_API_ID_BODYHEIGHT: i32 = 1013;
pub const ROBOT_SPORT_API_ID_SPEEDLEVEL: i32 = 1015;
pub const ROBOT_SPORT_API_ID_LEFTSIDEGAIT: i32 = 1016;
pub const ROBOT_SPORT_API_ID_RIGHTSIDEGAIT: i32 = 1017;
pub const ROBOT_SPORT_API_ID_HANDSTAND: i32 = 1018;
pub const ROBOT_SPORT_API_ID_BIPEDSTAND: i32 = 1019;
pub const ROBOT_SPORT_API_ID_FRONTFLIP: i32 = 1020;
pub const ROBOT_SPORT_API_ID_BACKFLIP: i32 = 1021;
pub const ROBOT_SPORT_API_ID_GREETING: i32 = 1022;
pub const ROBOT_SPORT_API_ID_HEART: i32 = 1023;
pub const ROBOT_SPORT_API_ID_CONTENT: i32 = 1024;
pub const ROBOT_SPORT_API_ID_DANCE1: i32 = 1025;
pub const ROBOT_SPORT_API_ID_DANCE2: i32 = 1026;
pub const ROBOT_SPORT_API_ID_HANDSHAKE: i32 = 1027;
pub const ROBOT_SPORT_API_ID_STRETCH: i32 = 1028;
pub const ROBOT_SPORT_API_ID_SIT: i32 = 1029;
pub const ROBOT_SPORT_API_ID_FRONTJUMP: i32 = 1030;
pub const ROBOT_SPORT_API_ID_PUSHUP: i32 = 1031;
pub const ROBOT_SPORT_API_ID_UPJUMP: i32 = 1032;
pub const ROBOT_SPORT_API_ID_SETAUTORECOVERY: i32 = 1040;
pub const ROBOT_SPORT_API_ID_SWITCHJOYSTICK: i32 = 1041;
pub const ROBOT_SPORT_API_ID_GETSTATE: i32 = 1034;
pub const UT_ROBOT_SPORT_ERR_SERVER_OVERTIME: i32 = 4201;
pub const UT_ROBOT_SPORT_ERR_SERVER_NOT_INIT: i32 = 4205;
pub const API_IDS: &[(i32, i32)] = &[
    (ROBOT_SPORT_API_ID_DAMP, 0),
    (ROBOT_SPORT_API_ID_BALANCESTAND, 0),
    (ROBOT_SPORT_API_ID_STOPMOVE, 0),
    (ROBOT_SPORT_API_ID_STANDUP, 0),
    (ROBOT_SPORT_API_ID_STANDDOWN, 0),
    (ROBOT_SPORT_API_ID_RECOVERYSTAND, 0),
    (ROBOT_SPORT_API_ID_EULER, 0),
    (ROBOT_SPORT_API_ID_MOVE, 0),
    (ROBOT_SPORT_API_ID_BODYPOSITION, 0),
    (ROBOT_SPORT_API_ID_SWITCHGAIT, 0),
    (ROBOT_SPORT_API_ID_BODYHEIGHT, 0),
    (ROBOT_SPORT_API_ID_SPEEDLEVEL, 0),
    (ROBOT_SPORT_API_ID_LEFTSIDEGAIT, 0),
    (ROBOT_SPORT_API_ID_RIGHTSIDEGAIT, 0),
    (ROBOT_SPORT_API_ID_HANDSTAND, 0),
    (ROBOT_SPORT_API_ID_BIPEDSTAND, 0),
    (ROBOT_SPORT_API_ID_FRONTFLIP, 0),
    (ROBOT_SPORT_API_ID_BACKFLIP, 0),
    (ROBOT_SPORT_API_ID_GREETING, 0),
    (ROBOT_SPORT_API_ID_HEART, 0),
    (ROBOT_SPORT_API_ID_CONTENT, 0),
    (ROBOT_SPORT_API_ID_DANCE1, 0),
    (ROBOT_SPORT_API_ID_DANCE2, 0),
    (ROBOT_SPORT_API_ID_HANDSHAKE, 0),
    (ROBOT_SPORT_API_ID_STRETCH, 0),
    (ROBOT_SPORT_API_ID_SIT, 0),
    (ROBOT_SPORT_API_ID_FRONTJUMP, 0),
    (ROBOT_SPORT_API_ID_PUSHUP, 0),
    (ROBOT_SPORT_API_ID_UPJUMP, 0),
    (ROBOT_SPORT_API_ID_SETAUTORECOVERY, 0),
    (ROBOT_SPORT_API_ID_SWITCHJOYSTICK, 0),
    (ROBOT_SPORT_API_ID_GETSTATE, 0),
];

/// `sport` 服务的类型化异步接口。
#[derive(Clone)]
pub struct SportClient<T = RpcClient> {
    rpc: T,
}

impl SportClient<RpcClient> {
    /// 以 C++ 默认优先级连接并注册服务 API ID。
    pub async fn connect(factory: &crate::transport::ChannelFactory) -> Result<Self> {
        Ok(Self::new(
            RpcClient::connect(factory, SERVICE_NAME, API_VERSION, API_IDS.iter().copied()).await?,
        ))
    }
}

impl<T: ClientTransport> SportClient<T> {
    pub fn new(rpc: T) -> Self {
        Self { rpc }
    }

    pub fn transport(&self) -> &T {
        &self.rpc
    }

    pub async fn damp(&self) -> Result<()> {
        self.rpc
            .call(ROBOT_SPORT_API_ID_DAMP, String::new())
            .await
            .map(|_| ())
    }

    pub async fn balance_stand(&self) -> Result<()> {
        self.rpc
            .call(ROBOT_SPORT_API_ID_BALANCESTAND, String::new())
            .await
            .map(|_| ())
    }

    pub async fn stop_move(&self) -> Result<()> {
        self.rpc
            .call(ROBOT_SPORT_API_ID_STOPMOVE, String::new())
            .await
            .map(|_| ())
    }

    pub async fn stand_up(&self) -> Result<()> {
        self.rpc
            .call(ROBOT_SPORT_API_ID_STANDUP, String::new())
            .await
            .map(|_| ())
    }

    pub async fn stand_down(&self) -> Result<()> {
        self.rpc
            .call(ROBOT_SPORT_API_ID_STANDDOWN, String::new())
            .await
            .map(|_| ())
    }

    pub async fn recovery_stand(&self) -> Result<()> {
        self.rpc
            .call(ROBOT_SPORT_API_ID_RECOVERYSTAND, String::new())
            .await
            .map(|_| ())
    }

    pub async fn euler(&self, roll: f32, pitch: f32, yaw: f32) -> Result<()> {
        self.rpc
            .call(
                ROBOT_SPORT_API_ID_EULER,
                serde_json::json!({"x": roll, "y": pitch, "z": yaw}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn r#move(&self, vx: f32, vy: f32, vyaw: f32) -> Result<()> {
        self.rpc
            .call(
                ROBOT_SPORT_API_ID_MOVE,
                serde_json::json!({"x": vx, "y": vy, "z": vyaw}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn switch_gait(&self, gait_type: i32) -> Result<()> {
        self.rpc
            .call(
                ROBOT_SPORT_API_ID_SWITCHGAIT,
                serde_json::json!({"data": gait_type}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn body_height(&self, height: f32) -> Result<()> {
        self.rpc
            .call(
                ROBOT_SPORT_API_ID_BODYHEIGHT,
                serde_json::json!({"data": height}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn speed_level(&self, level: i32) -> Result<()> {
        self.rpc
            .call(
                ROBOT_SPORT_API_ID_SPEEDLEVEL,
                serde_json::json!({"data": level}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn body_position(&self, x: f32, y: f32, z: f32, yaw: f32) -> Result<()> {
        self.rpc
            .call(
                ROBOT_SPORT_API_ID_BODYPOSITION,
                serde_json::json!({"x": x, "y": y, "z": z, "yaw": yaw}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn left_side_gait(&self, enter: i32) -> Result<()> {
        self.rpc
            .call(
                ROBOT_SPORT_API_ID_LEFTSIDEGAIT,
                serde_json::json!({"data": enter}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn right_side_gait(&self, enter: i32) -> Result<()> {
        self.rpc
            .call(
                ROBOT_SPORT_API_ID_RIGHTSIDEGAIT,
                serde_json::json!({"data": enter}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn hand_stand(&self, enter: i32) -> Result<()> {
        self.rpc
            .call(
                ROBOT_SPORT_API_ID_HANDSTAND,
                serde_json::json!({"data": enter}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn biped_stand(&self, enter: i32) -> Result<()> {
        self.rpc
            .call(
                ROBOT_SPORT_API_ID_BIPEDSTAND,
                serde_json::json!({"data": enter}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn front_flip(&self) -> Result<()> {
        self.rpc
            .call(ROBOT_SPORT_API_ID_FRONTFLIP, String::new())
            .await
            .map(|_| ())
    }

    pub async fn back_flip(&self) -> Result<()> {
        self.rpc
            .call(ROBOT_SPORT_API_ID_BACKFLIP, String::new())
            .await
            .map(|_| ())
    }

    pub async fn greeting(&self) -> Result<()> {
        self.rpc
            .call(ROBOT_SPORT_API_ID_GREETING, String::new())
            .await
            .map(|_| ())
    }

    pub async fn heart(&self) -> Result<()> {
        self.rpc
            .call(ROBOT_SPORT_API_ID_HEART, String::new())
            .await
            .map(|_| ())
    }

    pub async fn content(&self) -> Result<()> {
        self.rpc
            .call(ROBOT_SPORT_API_ID_CONTENT, String::new())
            .await
            .map(|_| ())
    }

    pub async fn dance1(&self) -> Result<()> {
        self.rpc
            .call(ROBOT_SPORT_API_ID_DANCE1, String::new())
            .await
            .map(|_| ())
    }

    pub async fn dance2(&self) -> Result<()> {
        self.rpc
            .call(ROBOT_SPORT_API_ID_DANCE2, String::new())
            .await
            .map(|_| ())
    }

    pub async fn handshake(&self) -> Result<()> {
        self.rpc
            .call(ROBOT_SPORT_API_ID_HANDSHAKE, String::new())
            .await
            .map(|_| ())
    }

    pub async fn stretch(&self) -> Result<()> {
        self.rpc
            .call(ROBOT_SPORT_API_ID_STRETCH, String::new())
            .await
            .map(|_| ())
    }

    pub async fn sit(&self, enter: i32) -> Result<()> {
        self.rpc
            .call(
                ROBOT_SPORT_API_ID_SIT,
                serde_json::json!({"data": enter}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn front_jump(&self) -> Result<()> {
        self.rpc
            .call(ROBOT_SPORT_API_ID_FRONTJUMP, String::new())
            .await
            .map(|_| ())
    }

    pub async fn push_up(&self) -> Result<()> {
        self.rpc
            .call(ROBOT_SPORT_API_ID_PUSHUP, String::new())
            .await
            .map(|_| ())
    }

    pub async fn up_jump(&self) -> Result<()> {
        self.rpc
            .call(ROBOT_SPORT_API_ID_UPJUMP, String::new())
            .await
            .map(|_| ())
    }

    pub async fn set_auto_recovery(&self, switch_on: i32) -> Result<()> {
        self.rpc
            .call(
                ROBOT_SPORT_API_ID_SETAUTORECOVERY,
                serde_json::json!({"data": switch_on}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn switch_joystick(&self, switch_on: i32) -> Result<()> {
        self.rpc
            .call(
                ROBOT_SPORT_API_ID_SWITCHJOYSTICK,
                serde_json::json!({"data": switch_on}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn get_state(&self) -> Result<std::collections::BTreeMap<String, String>> {
        let response = self
            .rpc
            .call_with_status(ROBOT_SPORT_API_ID_GETSTATE, String::new())
            .await;
        crate::robot::parse_unconditional_response(response, |data| {
            // C++ FromJsonString("") 得到 null；FromAny(map) 将其视为空映射。
            Ok(
                serde_json::from_str::<Option<std::collections::BTreeMap<String, String>>>(
                    if data.is_empty() { "null" } else { data },
                )?
                .unwrap_or_default(),
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::ROBOT_SPORT_API_ID_BACKFLIP;
    use super::ROBOT_SPORT_API_ID_BALANCESTAND;
    use super::ROBOT_SPORT_API_ID_BIPEDSTAND;
    use super::ROBOT_SPORT_API_ID_BODYHEIGHT;
    use super::ROBOT_SPORT_API_ID_BODYPOSITION;
    use super::ROBOT_SPORT_API_ID_CONTENT;
    use super::ROBOT_SPORT_API_ID_DAMP;
    use super::ROBOT_SPORT_API_ID_DANCE1;
    use super::ROBOT_SPORT_API_ID_DANCE2;
    use super::ROBOT_SPORT_API_ID_EULER;
    use super::ROBOT_SPORT_API_ID_FRONTFLIP;
    use super::ROBOT_SPORT_API_ID_FRONTJUMP;
    use super::ROBOT_SPORT_API_ID_GETSTATE;
    use super::ROBOT_SPORT_API_ID_GREETING;
    use super::ROBOT_SPORT_API_ID_HANDSHAKE;
    use super::ROBOT_SPORT_API_ID_HANDSTAND;
    use super::ROBOT_SPORT_API_ID_HEART;
    use super::ROBOT_SPORT_API_ID_LEFTSIDEGAIT;
    use super::ROBOT_SPORT_API_ID_MOVE;
    use super::ROBOT_SPORT_API_ID_PUSHUP;
    use super::ROBOT_SPORT_API_ID_RECOVERYSTAND;
    use super::ROBOT_SPORT_API_ID_RIGHTSIDEGAIT;
    use super::ROBOT_SPORT_API_ID_SETAUTORECOVERY;
    use super::ROBOT_SPORT_API_ID_SIT;
    use super::ROBOT_SPORT_API_ID_SPEEDLEVEL;
    use super::ROBOT_SPORT_API_ID_STANDDOWN;
    use super::ROBOT_SPORT_API_ID_STANDUP;
    use super::ROBOT_SPORT_API_ID_STOPMOVE;
    use super::ROBOT_SPORT_API_ID_STRETCH;
    use super::ROBOT_SPORT_API_ID_SWITCHGAIT;
    use super::ROBOT_SPORT_API_ID_SWITCHJOYSTICK;
    use super::ROBOT_SPORT_API_ID_UPJUMP;
    use super::SportClient;
    use crate::robot::test_support::MockTransport;
    #[tokio::test]
    async fn cpp_command_contracts() {
        let rpc = MockTransport::default();
        let client = SportClient::new(rpc.clone());
        client.damp().await.unwrap();
        rpc.assert_request(ROBOT_SPORT_API_ID_DAMP, None, false)
            .await;
        client.balance_stand().await.unwrap();
        rpc.assert_request(ROBOT_SPORT_API_ID_BALANCESTAND, None, false)
            .await;
        client.stop_move().await.unwrap();
        rpc.assert_request(ROBOT_SPORT_API_ID_STOPMOVE, None, false)
            .await;
        client.stand_up().await.unwrap();
        rpc.assert_request(ROBOT_SPORT_API_ID_STANDUP, None, false)
            .await;
        client.stand_down().await.unwrap();
        rpc.assert_request(ROBOT_SPORT_API_ID_STANDDOWN, None, false)
            .await;
        client.recovery_stand().await.unwrap();
        rpc.assert_request(ROBOT_SPORT_API_ID_RECOVERYSTAND, None, false)
            .await;
        client.euler(1.25, 1.25, 1.25).await.unwrap();
        rpc.assert_request(
            ROBOT_SPORT_API_ID_EULER,
            Some(serde_json::json!({"x": 1.25, "y": 1.25, "z": 1.25})),
            false,
        )
        .await;
        client.r#move(1.25, 1.25, 1.25).await.unwrap();
        rpc.assert_request(
            ROBOT_SPORT_API_ID_MOVE,
            Some(serde_json::json!({"x": 1.25, "y": 1.25, "z": 1.25})),
            false,
        )
        .await;
        client.switch_gait(2).await.unwrap();
        rpc.assert_request(
            ROBOT_SPORT_API_ID_SWITCHGAIT,
            Some(serde_json::json!({"data": 2})),
            false,
        )
        .await;
        client.body_height(1.25).await.unwrap();
        rpc.assert_request(
            ROBOT_SPORT_API_ID_BODYHEIGHT,
            Some(serde_json::json!({"data": 1.25})),
            false,
        )
        .await;
        client.speed_level(2).await.unwrap();
        rpc.assert_request(
            ROBOT_SPORT_API_ID_SPEEDLEVEL,
            Some(serde_json::json!({"data": 2})),
            false,
        )
        .await;
        client.body_position(1.25, 1.25, 1.25, 1.25).await.unwrap();
        rpc.assert_request(
            ROBOT_SPORT_API_ID_BODYPOSITION,
            Some(serde_json::json!({"x": 1.25, "y": 1.25, "z": 1.25, "yaw": 1.25})),
            false,
        )
        .await;
        client.left_side_gait(2).await.unwrap();
        rpc.assert_request(
            ROBOT_SPORT_API_ID_LEFTSIDEGAIT,
            Some(serde_json::json!({"data": 2})),
            false,
        )
        .await;
        client.right_side_gait(2).await.unwrap();
        rpc.assert_request(
            ROBOT_SPORT_API_ID_RIGHTSIDEGAIT,
            Some(serde_json::json!({"data": 2})),
            false,
        )
        .await;
        client.hand_stand(2).await.unwrap();
        rpc.assert_request(
            ROBOT_SPORT_API_ID_HANDSTAND,
            Some(serde_json::json!({"data": 2})),
            false,
        )
        .await;
        client.biped_stand(2).await.unwrap();
        rpc.assert_request(
            ROBOT_SPORT_API_ID_BIPEDSTAND,
            Some(serde_json::json!({"data": 2})),
            false,
        )
        .await;
        client.front_flip().await.unwrap();
        rpc.assert_request(ROBOT_SPORT_API_ID_FRONTFLIP, None, false)
            .await;
        client.back_flip().await.unwrap();
        rpc.assert_request(ROBOT_SPORT_API_ID_BACKFLIP, None, false)
            .await;
        client.greeting().await.unwrap();
        rpc.assert_request(ROBOT_SPORT_API_ID_GREETING, None, false)
            .await;
        client.heart().await.unwrap();
        rpc.assert_request(ROBOT_SPORT_API_ID_HEART, None, false)
            .await;
        client.content().await.unwrap();
        rpc.assert_request(ROBOT_SPORT_API_ID_CONTENT, None, false)
            .await;
        client.dance1().await.unwrap();
        rpc.assert_request(ROBOT_SPORT_API_ID_DANCE1, None, false)
            .await;
        client.dance2().await.unwrap();
        rpc.assert_request(ROBOT_SPORT_API_ID_DANCE2, None, false)
            .await;
        client.handshake().await.unwrap();
        rpc.assert_request(ROBOT_SPORT_API_ID_HANDSHAKE, None, false)
            .await;
        client.stretch().await.unwrap();
        rpc.assert_request(ROBOT_SPORT_API_ID_STRETCH, None, false)
            .await;
        client.sit(2).await.unwrap();
        rpc.assert_request(
            ROBOT_SPORT_API_ID_SIT,
            Some(serde_json::json!({"data": 2})),
            false,
        )
        .await;
        client.front_jump().await.unwrap();
        rpc.assert_request(ROBOT_SPORT_API_ID_FRONTJUMP, None, false)
            .await;
        client.push_up().await.unwrap();
        rpc.assert_request(ROBOT_SPORT_API_ID_PUSHUP, None, false)
            .await;
        client.up_jump().await.unwrap();
        rpc.assert_request(ROBOT_SPORT_API_ID_UPJUMP, None, false)
            .await;
        client.set_auto_recovery(2).await.unwrap();
        rpc.assert_request(
            ROBOT_SPORT_API_ID_SETAUTORECOVERY,
            Some(serde_json::json!({"data": 2})),
            false,
        )
        .await;
        client.switch_joystick(2).await.unwrap();
        rpc.assert_request(
            ROBOT_SPORT_API_ID_SWITCHJOYSTICK,
            Some(serde_json::json!({"data": 2})),
            false,
        )
        .await;
    }

    #[tokio::test]
    async fn additional_cpp_wire_contracts() {
        let rpc = MockTransport::default();
        let c = SportClient::new(rpc.clone());
        rpc.respond(Ok(r#"{"state":"ready"}"#.into())).await;
        assert_eq!(c.get_state().await.unwrap()["state"], "ready");
        rpc.assert_request(ROBOT_SPORT_API_ID_GETSTATE, None, false)
            .await;
    }

    #[tokio::test]
    async fn state_query_parses_before_status_and_accepts_cpp_empty_maps() {
        let rpc = MockTransport::default();
        let client = SportClient::new(rpc.clone());
        rpc.respond_with_status(0, r#"{"mode":"walk"}"#).await;
        assert_eq!(client.get_state().await.unwrap()["mode"], "walk");
        rpc.respond_with_status(7, r#"{"mode":"walk"}"#).await;
        assert!(matches!(
            client.get_state().await,
            Err(crate::Error::Remote(7))
        ));
        rpc.respond_with_status(7, "broken").await;
        assert!(matches!(
            client.get_state().await,
            Err(crate::Error::Json(_))
        ));
        rpc.respond(Err(crate::Error::Closed)).await;
        assert!(matches!(
            client.get_state().await,
            Err(crate::Error::Closed)
        ));
        for data in ["", "null", "{}"] {
            rpc.respond(Ok(data.into())).await;
            assert!(client.get_state().await.unwrap().is_empty());
        }
    }
}
