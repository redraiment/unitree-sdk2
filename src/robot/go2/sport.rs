//! GO2 运动客户端。协议遵循 C++ SDK。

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
pub const ROBOT_SPORT_API_ID_SIT: i32 = 1009;
pub const ROBOT_SPORT_API_ID_RISESIT: i32 = 1010;
pub const ROBOT_SPORT_API_ID_SPEEDLEVEL: i32 = 1015;
pub const ROBOT_SPORT_API_ID_HELLO: i32 = 1016;
pub const ROBOT_SPORT_API_ID_STRETCH: i32 = 1017;
pub const ROBOT_SPORT_API_ID_CONTENT: i32 = 1020;
pub const ROBOT_SPORT_API_ID_DANCE1: i32 = 1022;
pub const ROBOT_SPORT_API_ID_DANCE2: i32 = 1023;
pub const ROBOT_SPORT_API_ID_SWITCHJOYSTICK: i32 = 1027;
pub const ROBOT_SPORT_API_ID_POSE: i32 = 1028;
pub const ROBOT_SPORT_API_ID_SCRAPE: i32 = 1029;
pub const ROBOT_SPORT_API_ID_FRONTFLIP: i32 = 1030;
pub const ROBOT_SPORT_API_ID_FRONTJUMP: i32 = 1031;
pub const ROBOT_SPORT_API_ID_FRONTPOUNCE: i32 = 1032;
pub const ROBOT_SPORT_API_ID_HEART: i32 = 1036;
pub const ROBOT_SPORT_API_ID_STATICWALK: i32 = 1061;
pub const ROBOT_SPORT_API_ID_TROTRUN: i32 = 1062;
pub const ROBOT_SPORT_API_ID_ECONOMICGAIT: i32 = 1063;
pub const ROBOT_SPORT_API_ID_LEFTFLIP: i32 = 2041;
pub const ROBOT_SPORT_API_ID_BACKFLIP: i32 = 2043;
pub const ROBOT_SPORT_API_ID_HANDSTAND: i32 = 2044;
pub const ROBOT_SPORT_API_ID_FREEWALK: i32 = 2045;
pub const ROBOT_SPORT_API_ID_FREEBOUND: i32 = 2046;
pub const ROBOT_SPORT_API_ID_FREEJUMP: i32 = 2047;
pub const ROBOT_SPORT_API_ID_FREEAVOID: i32 = 2048;
pub const ROBOT_SPORT_API_ID_CLASSICWALK: i32 = 2049;
pub const ROBOT_SPORT_API_ID_WALKUPRIGHT: i32 = 2050;
pub const ROBOT_SPORT_API_ID_CROSSSTEP: i32 = 2051;
pub const ROBOT_SPORT_API_ID_AUTORECOVERY_SET: i32 = 2054;
pub const ROBOT_SPORT_API_ID_AUTORECOVERY_GET: i32 = 2055;
pub const ROBOT_SPORT_API_ID_SWITCHAVOIDMODE: i32 = 2058;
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
    (ROBOT_SPORT_API_ID_EULER, 0),
    (ROBOT_SPORT_API_ID_MOVE, 0),
    (ROBOT_SPORT_API_ID_SIT, 0),
    (ROBOT_SPORT_API_ID_RISESIT, 0),
    (ROBOT_SPORT_API_ID_SPEEDLEVEL, 0),
    (ROBOT_SPORT_API_ID_HELLO, 0),
    (ROBOT_SPORT_API_ID_STRETCH, 0),
    (ROBOT_SPORT_API_ID_CONTENT, 0),
    (ROBOT_SPORT_API_ID_DANCE1, 0),
    (ROBOT_SPORT_API_ID_DANCE2, 0),
    (ROBOT_SPORT_API_ID_SWITCHJOYSTICK, 0),
    (ROBOT_SPORT_API_ID_POSE, 0),
    (ROBOT_SPORT_API_ID_SCRAPE, 0),
    (ROBOT_SPORT_API_ID_FRONTFLIP, 0),
    (ROBOT_SPORT_API_ID_FRONTJUMP, 0),
    (ROBOT_SPORT_API_ID_FRONTPOUNCE, 0),
    (ROBOT_SPORT_API_ID_HEART, 0),
    (ROBOT_SPORT_API_ID_STATICWALK, 0),
    (ROBOT_SPORT_API_ID_TROTRUN, 0),
    (ROBOT_SPORT_API_ID_ECONOMICGAIT, 0),
    (ROBOT_SPORT_API_ID_LEFTFLIP, 0),
    (ROBOT_SPORT_API_ID_BACKFLIP, 0),
    (ROBOT_SPORT_API_ID_HANDSTAND, 0),
    (ROBOT_SPORT_API_ID_FREEWALK, 0),
    (ROBOT_SPORT_API_ID_FREEBOUND, 0),
    (ROBOT_SPORT_API_ID_FREEJUMP, 0),
    (ROBOT_SPORT_API_ID_FREEAVOID, 0),
    (ROBOT_SPORT_API_ID_CLASSICWALK, 0),
    (ROBOT_SPORT_API_ID_WALKUPRIGHT, 0),
    (ROBOT_SPORT_API_ID_CROSSSTEP, 0),
    (ROBOT_SPORT_API_ID_AUTORECOVERY_SET, 0),
    (ROBOT_SPORT_API_ID_AUTORECOVERY_GET, 0),
    (ROBOT_SPORT_API_ID_SWITCHAVOIDMODE, 0),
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
            .notify(
                ROBOT_SPORT_API_ID_EULER,
                serde_json::json!({"x": roll, "y": pitch, "z": yaw}).to_string(),
            )
            .await
    }

    pub async fn r#move(&self, vx: f32, vy: f32, vyaw: f32) -> Result<()> {
        self.rpc
            .notify(
                ROBOT_SPORT_API_ID_MOVE,
                serde_json::json!({"x": vx, "y": vy, "z": vyaw}).to_string(),
            )
            .await
    }

    pub async fn sit(&self) -> Result<()> {
        self.rpc
            .call(ROBOT_SPORT_API_ID_SIT, String::new())
            .await
            .map(|_| ())
    }

    pub async fn rise_sit(&self) -> Result<()> {
        self.rpc
            .call(ROBOT_SPORT_API_ID_RISESIT, String::new())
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

    pub async fn hello(&self) -> Result<()> {
        self.rpc
            .call(ROBOT_SPORT_API_ID_HELLO, String::new())
            .await
            .map(|_| ())
    }

    pub async fn stretch(&self) -> Result<()> {
        self.rpc
            .call(ROBOT_SPORT_API_ID_STRETCH, String::new())
            .await
            .map(|_| ())
    }

    pub async fn switch_joystick(&self, flag: bool) -> Result<()> {
        self.rpc
            .call(
                ROBOT_SPORT_API_ID_SWITCHJOYSTICK,
                serde_json::json!({"data": flag}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn content(&self) -> Result<()> {
        self.rpc
            .call(ROBOT_SPORT_API_ID_CONTENT, String::new())
            .await
            .map(|_| ())
    }

    pub async fn heart(&self) -> Result<()> {
        self.rpc
            .call(ROBOT_SPORT_API_ID_HEART, String::new())
            .await
            .map(|_| ())
    }

    pub async fn pose(&self, flag: bool) -> Result<()> {
        self.rpc
            .call(
                ROBOT_SPORT_API_ID_POSE,
                serde_json::json!({"data": flag}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn scrape(&self) -> Result<()> {
        self.rpc
            .call(ROBOT_SPORT_API_ID_SCRAPE, String::new())
            .await
            .map(|_| ())
    }

    pub async fn front_flip(&self) -> Result<()> {
        self.rpc
            .call(ROBOT_SPORT_API_ID_FRONTFLIP, String::new())
            .await
            .map(|_| ())
    }

    pub async fn front_jump(&self) -> Result<()> {
        self.rpc
            .call(ROBOT_SPORT_API_ID_FRONTJUMP, String::new())
            .await
            .map(|_| ())
    }

    pub async fn front_pounce(&self) -> Result<()> {
        self.rpc
            .call(ROBOT_SPORT_API_ID_FRONTPOUNCE, String::new())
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

    pub async fn left_flip(&self) -> Result<()> {
        self.rpc
            .call(ROBOT_SPORT_API_ID_LEFTFLIP, String::new())
            .await
            .map(|_| ())
    }

    pub async fn back_flip(&self) -> Result<()> {
        self.rpc
            .call(ROBOT_SPORT_API_ID_BACKFLIP, String::new())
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

    pub async fn free_walk(&self) -> Result<()> {
        self.rpc
            .call(
                ROBOT_SPORT_API_ID_FREEWALK,
                serde_json::json!({"data": true}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn free_bound(&self, flag: bool) -> Result<()> {
        self.rpc
            .call(
                ROBOT_SPORT_API_ID_FREEBOUND,
                serde_json::json!({"data": flag}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn free_jump(&self, flag: bool) -> Result<()> {
        self.rpc
            .call(
                ROBOT_SPORT_API_ID_FREEJUMP,
                serde_json::json!({"data": flag}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn free_avoid(&self, flag: bool) -> Result<()> {
        self.rpc
            .call(
                ROBOT_SPORT_API_ID_FREEAVOID,
                serde_json::json!({"data": flag}).to_string(),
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

    pub async fn walk_upright(&self, flag: bool) -> Result<()> {
        self.rpc
            .call(
                ROBOT_SPORT_API_ID_WALKUPRIGHT,
                serde_json::json!({"data": flag}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn cross_step(&self, flag: bool) -> Result<()> {
        self.rpc
            .call(
                ROBOT_SPORT_API_ID_CROSSSTEP,
                serde_json::json!({"data": flag}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn auto_recover_set(&self, flag: bool) -> Result<()> {
        self.rpc
            .call(
                ROBOT_SPORT_API_ID_AUTORECOVERY_SET,
                serde_json::json!({"data": flag}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn static_walk(&self) -> Result<()> {
        self.rpc
            .call(ROBOT_SPORT_API_ID_STATICWALK, String::new())
            .await
            .map(|_| ())
    }

    pub async fn trot_run(&self) -> Result<()> {
        self.rpc
            .call(ROBOT_SPORT_API_ID_TROTRUN, String::new())
            .await
            .map(|_| ())
    }

    pub async fn economic_gait(&self) -> Result<()> {
        self.rpc
            .call(ROBOT_SPORT_API_ID_ECONOMICGAIT, String::new())
            .await
            .map(|_| ())
    }

    pub async fn switch_avoid_mode(&self) -> Result<()> {
        self.rpc
            .call(ROBOT_SPORT_API_ID_SWITCHAVOIDMODE, String::new())
            .await
            .map(|_| ())
    }

    pub async fn auto_recover_get(&self) -> Result<bool> {
        let response = self
            .rpc
            .call(ROBOT_SPORT_API_ID_AUTORECOVERY_GET, String::new())
            .await?;
        crate::robot::response_cpp_bool_field(&response, "data")
    }

    /// 与 Python 兼容的 `auto_recover_set` 拼写形式。
    pub async fn auto_recovery_set(&self, enabled: bool) -> Result<()> {
        self.auto_recover_set(enabled).await
    }

    pub async fn auto_recovery_get(&self) -> Result<bool> {
        self.auto_recover_get().await
    }
}

#[cfg(test)]
mod tests {
    use super::ROBOT_SPORT_API_ID_AUTORECOVERY_SET;
    use super::ROBOT_SPORT_API_ID_BACKFLIP;
    use super::ROBOT_SPORT_API_ID_BALANCESTAND;
    use super::ROBOT_SPORT_API_ID_CLASSICWALK;
    use super::ROBOT_SPORT_API_ID_CONTENT;
    use super::ROBOT_SPORT_API_ID_CROSSSTEP;
    use super::ROBOT_SPORT_API_ID_DAMP;
    use super::ROBOT_SPORT_API_ID_DANCE1;
    use super::ROBOT_SPORT_API_ID_DANCE2;
    use super::ROBOT_SPORT_API_ID_ECONOMICGAIT;
    use super::ROBOT_SPORT_API_ID_EULER;
    use super::ROBOT_SPORT_API_ID_FREEAVOID;
    use super::ROBOT_SPORT_API_ID_FREEBOUND;
    use super::ROBOT_SPORT_API_ID_FREEJUMP;
    use super::ROBOT_SPORT_API_ID_FREEWALK;
    use super::ROBOT_SPORT_API_ID_FRONTFLIP;
    use super::ROBOT_SPORT_API_ID_FRONTJUMP;
    use super::ROBOT_SPORT_API_ID_FRONTPOUNCE;
    use super::ROBOT_SPORT_API_ID_HANDSTAND;
    use super::ROBOT_SPORT_API_ID_HEART;
    use super::ROBOT_SPORT_API_ID_HELLO;
    use super::ROBOT_SPORT_API_ID_LEFTFLIP;
    use super::ROBOT_SPORT_API_ID_MOVE;
    use super::ROBOT_SPORT_API_ID_POSE;
    use super::ROBOT_SPORT_API_ID_RECOVERYSTAND;
    use super::ROBOT_SPORT_API_ID_RISESIT;
    use super::ROBOT_SPORT_API_ID_SCRAPE;
    use super::ROBOT_SPORT_API_ID_SIT;
    use super::ROBOT_SPORT_API_ID_SPEEDLEVEL;
    use super::ROBOT_SPORT_API_ID_STANDDOWN;
    use super::ROBOT_SPORT_API_ID_STANDUP;
    use super::ROBOT_SPORT_API_ID_STATICWALK;
    use super::ROBOT_SPORT_API_ID_STOPMOVE;
    use super::ROBOT_SPORT_API_ID_STRETCH;
    use super::ROBOT_SPORT_API_ID_SWITCHAVOIDMODE;
    use super::ROBOT_SPORT_API_ID_SWITCHJOYSTICK;
    use super::ROBOT_SPORT_API_ID_TROTRUN;
    use super::ROBOT_SPORT_API_ID_WALKUPRIGHT;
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
            true,
        )
        .await;
        client.r#move(1.25, 1.25, 1.25).await.unwrap();
        rpc.assert_request(
            ROBOT_SPORT_API_ID_MOVE,
            Some(serde_json::json!({"x": 1.25, "y": 1.25, "z": 1.25})),
            true,
        )
        .await;
        client.sit().await.unwrap();
        rpc.assert_request(ROBOT_SPORT_API_ID_SIT, None, false)
            .await;
        client.rise_sit().await.unwrap();
        rpc.assert_request(ROBOT_SPORT_API_ID_RISESIT, None, false)
            .await;
        client.speed_level(2).await.unwrap();
        rpc.assert_request(
            ROBOT_SPORT_API_ID_SPEEDLEVEL,
            Some(serde_json::json!({"data": 2})),
            false,
        )
        .await;
        client.hello().await.unwrap();
        rpc.assert_request(ROBOT_SPORT_API_ID_HELLO, None, false)
            .await;
        client.stretch().await.unwrap();
        rpc.assert_request(ROBOT_SPORT_API_ID_STRETCH, None, false)
            .await;
        client.switch_joystick(true).await.unwrap();
        rpc.assert_request(
            ROBOT_SPORT_API_ID_SWITCHJOYSTICK,
            Some(serde_json::json!({"data": true})),
            false,
        )
        .await;
        client.content().await.unwrap();
        rpc.assert_request(ROBOT_SPORT_API_ID_CONTENT, None, false)
            .await;
        client.heart().await.unwrap();
        rpc.assert_request(ROBOT_SPORT_API_ID_HEART, None, false)
            .await;
        client.pose(true).await.unwrap();
        rpc.assert_request(
            ROBOT_SPORT_API_ID_POSE,
            Some(serde_json::json!({"data": true})),
            false,
        )
        .await;
        client.scrape().await.unwrap();
        rpc.assert_request(ROBOT_SPORT_API_ID_SCRAPE, None, false)
            .await;
        client.front_flip().await.unwrap();
        rpc.assert_request(ROBOT_SPORT_API_ID_FRONTFLIP, None, false)
            .await;
        client.front_jump().await.unwrap();
        rpc.assert_request(ROBOT_SPORT_API_ID_FRONTJUMP, None, false)
            .await;
        client.front_pounce().await.unwrap();
        rpc.assert_request(ROBOT_SPORT_API_ID_FRONTPOUNCE, None, false)
            .await;
        client.dance1().await.unwrap();
        rpc.assert_request(ROBOT_SPORT_API_ID_DANCE1, None, false)
            .await;
        client.dance2().await.unwrap();
        rpc.assert_request(ROBOT_SPORT_API_ID_DANCE2, None, false)
            .await;
        client.left_flip().await.unwrap();
        rpc.assert_request(ROBOT_SPORT_API_ID_LEFTFLIP, None, false)
            .await;
        client.back_flip().await.unwrap();
        rpc.assert_request(ROBOT_SPORT_API_ID_BACKFLIP, None, false)
            .await;
        client.hand_stand(true).await.unwrap();
        rpc.assert_request(
            ROBOT_SPORT_API_ID_HANDSTAND,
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
        client.free_bound(true).await.unwrap();
        rpc.assert_request(
            ROBOT_SPORT_API_ID_FREEBOUND,
            Some(serde_json::json!({"data": true})),
            false,
        )
        .await;
        client.free_jump(true).await.unwrap();
        rpc.assert_request(
            ROBOT_SPORT_API_ID_FREEJUMP,
            Some(serde_json::json!({"data": true})),
            false,
        )
        .await;
        client.free_avoid(true).await.unwrap();
        rpc.assert_request(
            ROBOT_SPORT_API_ID_FREEAVOID,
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
        client.walk_upright(true).await.unwrap();
        rpc.assert_request(
            ROBOT_SPORT_API_ID_WALKUPRIGHT,
            Some(serde_json::json!({"data": true})),
            false,
        )
        .await;
        client.cross_step(true).await.unwrap();
        rpc.assert_request(
            ROBOT_SPORT_API_ID_CROSSSTEP,
            Some(serde_json::json!({"data": true})),
            false,
        )
        .await;
        client.auto_recover_set(true).await.unwrap();
        rpc.assert_request(
            ROBOT_SPORT_API_ID_AUTORECOVERY_SET,
            Some(serde_json::json!({"data": true})),
            false,
        )
        .await;
        client.static_walk().await.unwrap();
        rpc.assert_request(ROBOT_SPORT_API_ID_STATICWALK, None, false)
            .await;
        client.trot_run().await.unwrap();
        rpc.assert_request(ROBOT_SPORT_API_ID_TROTRUN, None, false)
            .await;
        client.economic_gait().await.unwrap();
        rpc.assert_request(ROBOT_SPORT_API_ID_ECONOMICGAIT, None, false)
            .await;
        client.switch_avoid_mode().await.unwrap();
        rpc.assert_request(ROBOT_SPORT_API_ID_SWITCHAVOIDMODE, None, false)
            .await;
    }

    #[tokio::test]
    async fn additional_cpp_wire_contracts() {
        let rpc = MockTransport::default();
        let c = SportClient::new(rpc.clone());
        rpc.respond(Ok(serde_json::json!({"data":true}).to_string()))
            .await;
        assert!(c.auto_recover_get().await.unwrap());
        rpc.assert_request(2055, None, false).await;
        c.auto_recovery_set(true).await.unwrap();
        rpc.assert_request(2054, Some(serde_json::json!({"data":true})), false)
            .await;
        rpc.respond(Ok(serde_json::json!({"data":false}).to_string()))
            .await;
        assert!(!c.auto_recovery_get().await.unwrap());
        rpc.assert_request(2055, None, false).await;
    }

    #[tokio::test]
    async fn boolean_query_accepts_cpp_numeric_truth_values() {
        let rpc = MockTransport::default();
        let client = SportClient::new(rpc.clone());
        for (value, expected) in [("-0.5", true), ("0", false)] {
            rpc.respond(Ok(format!(r#"{{"data":{value}}}"#))).await;
            assert_eq!(client.auto_recover_get().await.unwrap(), expected);
        }
    }
}
