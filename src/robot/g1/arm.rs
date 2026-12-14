//! G1 手臂客户端。协议遵循 C++ SDK。

use crate::Result;
use crate::protocol::rpc::RpcClient;
use crate::robot::ClientTransport;

pub const SERVICE_NAME: &str = "arm";
pub const API_VERSION: &str = "1.0.0.14";
pub const ROBOT_API_ID_ARM_ACTION_EXECUTE_ACTION: i32 = 7106;
pub const ROBOT_API_ID_ARM_ACTION_GET_ACTION_LIST: i32 = 7107;
pub const ROBOT_API_ID_ARM_ACTION_EXECUTE_CUSTOM_ACTION: i32 = 7108;
pub const ROBOT_API_ID_ARM_ACTION_STOP_CUSTOM_ACTION: i32 = 7113;
pub const UT_ROBOT_ARM_ACTION_ERR_ARMSDK: i32 = 7400;
pub const UT_ROBOT_ARM_ACTION_ERR_HOLDING: i32 = 7401;
pub const UT_ROBOT_ARM_ACTION_ERR_INVALID_ACTION_ID: i32 = 7402;
pub const UT_ROBOT_ARM_ACTION_ERR_INVALID_FSM_ID: i32 = 7404;
pub const API_IDS: &[(i32, i32)] = &[
    (ROBOT_API_ID_ARM_ACTION_EXECUTE_ACTION, 0),
    (ROBOT_API_ID_ARM_ACTION_GET_ACTION_LIST, 0),
    (ROBOT_API_ID_ARM_ACTION_EXECUTE_CUSTOM_ACTION, 0),
    (ROBOT_API_ID_ARM_ACTION_STOP_CUSTOM_ACTION, 0),
];

/// C++ 客户端内置的预设动作；当前动作列表应向机器人查询。
pub const ACTION_MAP: &[(&str, i32)] = &[
    ("release arm", 99),
    ("two-hand kiss", 11),
    ("left kiss", 12),
    // 上游 C++ 头文件把右吻误写成 12（与左吻重复）；13 才是固件的 blow_kiss_with_right_hand，
    // Python 客户端的 action_map 同样使用 13。
    ("right kiss", 13),
    ("hands up", 15),
    ("clap", 17),
    ("high five", 18),
    ("hug", 19),
    ("heart", 20),
    ("right heart", 21),
    ("reject", 22),
    ("right hand up", 23),
    ("x-ray", 24),
    ("face wave", 25),
    ("high wave", 26),
    ("shake hand", 27),
];

/// `arm` 服务的类型化异步接口。
#[derive(Clone)]
pub struct ArmActionClient<T = RpcClient> {
    rpc: T,
}

impl ArmActionClient<RpcClient> {
    /// 以 C++ 默认优先级连接并注册服务 API ID。
    pub async fn connect(factory: &crate::transport::ChannelFactory) -> Result<Self> {
        Ok(Self::new(
            RpcClient::connect(factory, SERVICE_NAME, API_VERSION, API_IDS.iter().copied()).await?,
        ))
    }
}

impl<T: ClientTransport> ArmActionClient<T> {
    pub fn new(rpc: T) -> Self {
        Self { rpc }
    }

    pub fn transport(&self) -> &T {
        &self.rpc
    }

    pub async fn execute_action(&self, action_id: i32) -> Result<()> {
        self.rpc
            .call(
                ROBOT_API_ID_ARM_ACTION_EXECUTE_ACTION,
                serde_json::json!({"action_id": action_id}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn execute_custom_action(&self, action_name: &str) -> Result<()> {
        // 保留 C++ 的字符串拼接契约，包括不转义名称的行为。
        let parameter = format!("{{\"action_name\":\"{action_name}\"}}");
        self.rpc
            .call(ROBOT_API_ID_ARM_ACTION_EXECUTE_CUSTOM_ACTION, parameter)
            .await
            .map(|_| ())
    }

    pub async fn stop_custom_action(&self) -> Result<()> {
        self.rpc
            .call(ROBOT_API_ID_ARM_ACTION_STOP_CUSTOM_ACTION, String::new())
            .await
            .map(|_| ())
    }

    pub async fn get_action_list(&self) -> Result<String> {
        self.rpc
            .call(ROBOT_API_ID_ARM_ACTION_GET_ACTION_LIST, String::new())
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::ACTION_MAP;
    use super::ArmActionClient;
    use super::ROBOT_API_ID_ARM_ACTION_EXECUTE_ACTION;
    use super::ROBOT_API_ID_ARM_ACTION_EXECUTE_CUSTOM_ACTION;
    use super::ROBOT_API_ID_ARM_ACTION_STOP_CUSTOM_ACTION;
    use crate::testing::mock::MockTransport;
    #[tokio::test]
    async fn actions_use_separate_preset_and_custom_ids() {
        let rpc = MockTransport::default();
        let client = ArmActionClient::new(rpc.clone());
        client.execute_action(99).await.unwrap();
        rpc.assert_request(
            ROBOT_API_ID_ARM_ACTION_EXECUTE_ACTION,
            Some(serde_json::json!({"action_id":99})),
            false,
        )
        .await;
        client.execute_custom_action("test").await.unwrap();
        rpc.assert_request(
            ROBOT_API_ID_ARM_ACTION_EXECUTE_CUSTOM_ACTION,
            Some(serde_json::json!({"action_name":"test"})),
            false,
        )
        .await;
        client.stop_custom_action().await.unwrap();
        rpc.assert_request(ROBOT_API_ID_ARM_ACTION_STOP_CUSTOM_ACTION, None, false)
            .await;
    }

    #[tokio::test]
    async fn additional_cpp_wire_contracts() {
        let rpc = MockTransport::default();
        let c = ArmActionClient::new(rpc.clone());
        rpc.respond(Ok("raw list".into())).await;
        assert_eq!(c.get_action_list().await.unwrap(), "raw list");
        rpc.assert_request(7107, None, false).await;
    }

    #[tokio::test]
    async fn right_kiss_maps_to_right_hand_action() {
        assert_eq!(
            ACTION_MAP
                .iter()
                .find(|(name, _)| *name == "right kiss")
                .unwrap()
                .1,
            13
        );
        let rpc = MockTransport::default();
        ArmActionClient::new(rpc.clone())
            .execute_custom_action("name\"quoted")
            .await
            .unwrap();
        let request = rpc.pop().await;
        assert_eq!(request.parameter, r#"{"action_name":"name"quoted"}"#);
    }
}
