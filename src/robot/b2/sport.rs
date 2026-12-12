//! B2 运动客户端。协议遵循 C++ SDK。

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
pub const ROBOT_SPORT_API_ID_MOVE: i32 = 1008;
pub const ROBOT_SPORT_API_ID_SWITCHGAIT: i32 = 1011;
pub const ROBOT_SPORT_API_ID_BODYHEIGHT: i32 = 1013;
pub const ROBOT_SPORT_API_ID_SPEEDLEVEL: i32 = 1015;
pub const ROBOT_SPORT_API_ID_TRAJECTORYFOLLOW: i32 = 1018;
pub const ROBOT_SPORT_API_ID_CONTINUOUSGAIT: i32 = 1019;
pub const ROBOT_SPORT_API_ID_MOVETOPOS: i32 = 1036;
pub const ROBOT_SPORT_API_ID_SWITCHMOVEMODE: i32 = 1038;
pub const ROBOT_SPORT_API_ID_VISIONWALK: i32 = 1101;
pub const ROBOT_SPORT_API_ID_HANDSTAND: i32 = 1039;
pub const ROBOT_SPORT_API_ID_AUTORECOVERY_SET: i32 = 1040;
pub const ROBOT_SPORT_API_ID_FREEWALK: i32 = 1045;
pub const ROBOT_SPORT_API_ID_CLASSICWALK: i32 = 1049;
pub const ROBOT_SPORT_API_ID_FASTWALK: i32 = 1050;
pub const ROBOT_SPORT_API_ID_FREEEULER: i32 = 1051;
pub const ROBOT_SPORT_API_ID_FREE_HEIGHT: i32 = 1052;
pub const ROBOT_SPORT_API_ID_GAIT_HEIGHT: i32 = 1053;
pub const UT_ROBOT_SPORT_ERR_CLIENT_POINT_PATH: i32 = 4101;
pub const UT_ROBOT_SPORT_ERR_SERVER_OVERTIME: i32 = 4201;
pub const UT_ROBOT_SPORT_ERR_SERVER_NOT_INIT: i32 = 4205;
pub const API_IDS: &[(i32, i32)] = &[
    (ROBOT_SPORT_API_ID_DAMP, 0),
    (ROBOT_SPORT_API_ID_BALANCESTAND, 0),
    (ROBOT_SPORT_API_ID_STOPMOVE, 0),
    (ROBOT_SPORT_API_ID_STANDUP, 0),
    (ROBOT_SPORT_API_ID_STANDDOWN, 0),
    (ROBOT_SPORT_API_ID_RECOVERYSTAND, 0),
    (ROBOT_SPORT_API_ID_MOVE, 0),
    (ROBOT_SPORT_API_ID_SWITCHGAIT, 0),
    (ROBOT_SPORT_API_ID_BODYHEIGHT, 0),
    (ROBOT_SPORT_API_ID_SPEEDLEVEL, 0),
    (ROBOT_SPORT_API_ID_TRAJECTORYFOLLOW, 0),
    (ROBOT_SPORT_API_ID_CONTINUOUSGAIT, 0),
    (ROBOT_SPORT_API_ID_MOVETOPOS, 0),
    (ROBOT_SPORT_API_ID_SWITCHMOVEMODE, 0),
    (ROBOT_SPORT_API_ID_VISIONWALK, 0),
    (ROBOT_SPORT_API_ID_HANDSTAND, 0),
    (ROBOT_SPORT_API_ID_AUTORECOVERY_SET, 0),
    (ROBOT_SPORT_API_ID_FREEWALK, 0),
    (ROBOT_SPORT_API_ID_CLASSICWALK, 0),
    (ROBOT_SPORT_API_ID_FASTWALK, 0),
    (ROBOT_SPORT_API_ID_FREEEULER, 0),
    (ROBOT_SPORT_API_ID_FREE_HEIGHT, 0),
    (ROBOT_SPORT_API_ID_GAIT_HEIGHT, 0),
];

/// 单个路径采样点，单位依次为米、弧度及距轨迹起点的秒数。
#[derive(Debug, Default, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PathPoint {
    pub t_from_start: f32,
    pub x: f32,
    pub y: f32,
    pub yaw: f32,
    pub vx: f32,
    pub vy: f32,
    pub vyaw: f32,
}
pub const SPORT_PATH_POINT_SIZE: usize = 30;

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

    pub async fn r#move(&self, vx: f32, vy: f32, vyaw: f32) -> Result<()> {
        self.rpc
            .call(
                ROBOT_SPORT_API_ID_MOVE,
                serde_json::json!({"x": vx, "y": vy, "z": vyaw}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn switch_gait(&self, d: i32) -> Result<()> {
        self.rpc
            .call(
                ROBOT_SPORT_API_ID_SWITCHGAIT,
                serde_json::json!({"data": d}).to_string(),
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

    pub async fn continuous_gait(&self, flag: bool) -> Result<()> {
        self.rpc
            .call(
                ROBOT_SPORT_API_ID_CONTINUOUSGAIT,
                serde_json::json!({"data": flag}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn move_to_pos(&self, x: f32, y: f32, yaw: f32) -> Result<()> {
        self.rpc
            .call(
                ROBOT_SPORT_API_ID_MOVETOPOS,
                serde_json::json!({"x": x, "y": y, "z": yaw}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn switch_move_mode(&self, flag: bool) -> Result<()> {
        self.rpc
            .call(
                ROBOT_SPORT_API_ID_SWITCHMOVEMODE,
                serde_json::json!({"data": flag}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn vision_walk(&self, flag: bool) -> Result<()> {
        self.rpc
            .call(
                ROBOT_SPORT_API_ID_VISIONWALK,
                serde_json::json!({"data": flag}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn hand_stand(&self, flag: bool) -> Result<()> {
        self.rpc
            .call(
                ROBOT_SPORT_API_ID_HANDSTAND,
                serde_json::json!({"data": flag}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn auto_recovery_set(&self, flag: bool) -> Result<()> {
        self.rpc
            .call(
                ROBOT_SPORT_API_ID_AUTORECOVERY_SET,
                serde_json::json!({"data": flag}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn free_walk(&self) -> Result<()> {
        self.rpc
            .call(
                ROBOT_SPORT_API_ID_FREEWALK,
                serde_json::json!({"data": true}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn classic_walk(&self, flag: bool) -> Result<()> {
        self.rpc
            .call(
                ROBOT_SPORT_API_ID_CLASSICWALK,
                serde_json::json!({"data": flag}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn fast_walk(&self, flag: bool) -> Result<()> {
        self.rpc
            .call(
                ROBOT_SPORT_API_ID_FASTWALK,
                serde_json::json!({"data": flag}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn euler(&self, roll: f32, pitch: f32, yaw: f32) -> Result<()> {
        self.rpc
            .call(
                ROBOT_SPORT_API_ID_FREEEULER,
                serde_json::json!({"x": roll, "y": pitch, "z": yaw}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn free_height(&self, flag: bool) -> Result<()> {
        self.rpc
            .call(
                ROBOT_SPORT_API_ID_FREE_HEIGHT,
                serde_json::json!({"data": flag}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn gait_height(&self, flag: bool) -> Result<()> {
        self.rpc
            .call(
                ROBOT_SPORT_API_ID_GAIT_HEIGHT,
                serde_json::json!({"data": flag}).to_string(),
            )
            .await
            .map(|_| ())
    }

    /// 与 C++ 一致：要求恰好 30 个点，发送后不等待回复。
    pub async fn trajectory_follow(&self, path: &[PathPoint]) -> Result<()> {
        if path.len() != SPORT_PATH_POINT_SIZE {
            return Err(crate::Error::Client(-3));
        }
        self.rpc
            .notify(
                ROBOT_SPORT_API_ID_TRAJECTORYFOLLOW,
                serde_json::to_string(path)?,
            )
            .await
    }

    /// 仅 Python 提供的便捷 API。C++ 在相同 API ID 上提供 `euler`。
    pub async fn free_euler(&self, flag: bool) -> Result<()> {
        self.rpc
            .call(
                ROBOT_SPORT_API_ID_FREEEULER,
                serde_json::json!({"data": flag}).to_string(),
            )
            .await
            .map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::PathPoint;
    use super::ROBOT_SPORT_API_ID_AUTORECOVERY_SET;
    use super::ROBOT_SPORT_API_ID_BALANCESTAND;
    use super::ROBOT_SPORT_API_ID_BODYHEIGHT;
    use super::ROBOT_SPORT_API_ID_CLASSICWALK;
    use super::ROBOT_SPORT_API_ID_CONTINUOUSGAIT;
    use super::ROBOT_SPORT_API_ID_DAMP;
    use super::ROBOT_SPORT_API_ID_FASTWALK;
    use super::ROBOT_SPORT_API_ID_FREE_HEIGHT;
    use super::ROBOT_SPORT_API_ID_FREEEULER;
    use super::ROBOT_SPORT_API_ID_FREEWALK;
    use super::ROBOT_SPORT_API_ID_GAIT_HEIGHT;
    use super::ROBOT_SPORT_API_ID_HANDSTAND;
    use super::ROBOT_SPORT_API_ID_MOVE;
    use super::ROBOT_SPORT_API_ID_MOVETOPOS;
    use super::ROBOT_SPORT_API_ID_RECOVERYSTAND;
    use super::ROBOT_SPORT_API_ID_SPEEDLEVEL;
    use super::ROBOT_SPORT_API_ID_STANDDOWN;
    use super::ROBOT_SPORT_API_ID_STANDUP;
    use super::ROBOT_SPORT_API_ID_STOPMOVE;
    use super::ROBOT_SPORT_API_ID_SWITCHGAIT;
    use super::ROBOT_SPORT_API_ID_SWITCHMOVEMODE;
    use super::ROBOT_SPORT_API_ID_VISIONWALK;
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
        client.continuous_gait(true).await.unwrap();
        rpc.assert_request(
            ROBOT_SPORT_API_ID_CONTINUOUSGAIT,
            Some(serde_json::json!({"data": true})),
            false,
        )
        .await;
        client.move_to_pos(1.25, 1.25, 1.25).await.unwrap();
        rpc.assert_request(
            ROBOT_SPORT_API_ID_MOVETOPOS,
            Some(serde_json::json!({"x": 1.25, "y": 1.25, "z": 1.25})),
            false,
        )
        .await;
        client.switch_move_mode(true).await.unwrap();
        rpc.assert_request(
            ROBOT_SPORT_API_ID_SWITCHMOVEMODE,
            Some(serde_json::json!({"data": true})),
            false,
        )
        .await;
        client.vision_walk(true).await.unwrap();
        rpc.assert_request(
            ROBOT_SPORT_API_ID_VISIONWALK,
            Some(serde_json::json!({"data": true})),
            false,
        )
        .await;
        client.hand_stand(true).await.unwrap();
        rpc.assert_request(
            ROBOT_SPORT_API_ID_HANDSTAND,
            Some(serde_json::json!({"data": true})),
            false,
        )
        .await;
        client.auto_recovery_set(true).await.unwrap();
        rpc.assert_request(
            ROBOT_SPORT_API_ID_AUTORECOVERY_SET,
            Some(serde_json::json!({"data": true})),
            false,
        )
        .await;
        client.free_walk().await.unwrap();
        rpc.assert_request(
            ROBOT_SPORT_API_ID_FREEWALK,
            Some(serde_json::json!({"data": true})),
            false,
        )
        .await;
        client.classic_walk(true).await.unwrap();
        rpc.assert_request(
            ROBOT_SPORT_API_ID_CLASSICWALK,
            Some(serde_json::json!({"data": true})),
            false,
        )
        .await;
        client.fast_walk(true).await.unwrap();
        rpc.assert_request(
            ROBOT_SPORT_API_ID_FASTWALK,
            Some(serde_json::json!({"data": true})),
            false,
        )
        .await;
        client.euler(1.25, 1.25, 1.25).await.unwrap();
        rpc.assert_request(
            ROBOT_SPORT_API_ID_FREEEULER,
            Some(serde_json::json!({"x": 1.25, "y": 1.25, "z": 1.25})),
            false,
        )
        .await;
        client.free_height(true).await.unwrap();
        rpc.assert_request(
            ROBOT_SPORT_API_ID_FREE_HEIGHT,
            Some(serde_json::json!({"data": true})),
            false,
        )
        .await;
        client.gait_height(true).await.unwrap();
        rpc.assert_request(
            ROBOT_SPORT_API_ID_GAIT_HEIGHT,
            Some(serde_json::json!({"data": true})),
            false,
        )
        .await;
    }
    #[tokio::test]
    async fn trajectory_requires_exact_size_and_preserves_all_fields() {
        let rpc = MockTransport::default();
        let client = SportClient::new(rpc.clone());
        assert!(matches!(
            client.trajectory_follow(&[]).await,
            Err(crate::Error::Client(-3))
        ));
        assert_eq!(rpc.len().await, 0);
        let path = [PathPoint {
            t_from_start: 0.5,
            x: 1.,
            y: 2.,
            yaw: 3.,
            vx: 4.,
            vy: 5.,
            vyaw: 6.,
        }; 30];
        client.trajectory_follow(&path).await.unwrap();
        rpc.assert_request(1018, Some(serde_json::to_value(path).unwrap()), true)
            .await;
    }

    #[tokio::test]
    async fn additional_cpp_wire_contracts() {
        let rpc = MockTransport::default();
        let c = SportClient::new(rpc.clone());
        c.free_euler(true).await.unwrap();
        rpc.assert_request(1051, Some(serde_json::json!({"data":true})), false)
            .await;
    }
}
