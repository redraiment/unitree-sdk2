//! B2 VUI 客户端，移植自仅在 Python 中提供的实现。

use crate::Result;
use crate::protocol::rpc::RpcClient;
use crate::robot::ClientTransport;

pub const SERVICE_NAME: &str = "vui";
pub const API_VERSION: &str = "1.0.0.0";
pub const ROBOT_VUI_API_ID_SETSWITCH: i32 = 1001;
pub const ROBOT_VUI_API_ID_GETSWITCH: i32 = 1002;
pub const ROBOT_VUI_API_ID_SETVOLUME: i32 = 1003;
pub const ROBOT_VUI_API_ID_GETVOLUME: i32 = 1004;
pub const ROBOT_VUI_API_ID_SETBRIGHTNESS: i32 = 1005;
pub const ROBOT_VUI_API_ID_GETBRIGHTNESS: i32 = 1006;
pub const UT_ROBOT_VUI_ERR_COMM: i32 = 100;
pub const API_IDS: &[(i32, i32)] = &[
    (ROBOT_VUI_API_ID_SETSWITCH, 0),
    (ROBOT_VUI_API_ID_GETSWITCH, 0),
    (ROBOT_VUI_API_ID_SETVOLUME, 0),
    (ROBOT_VUI_API_ID_GETVOLUME, 0),
    (ROBOT_VUI_API_ID_SETBRIGHTNESS, 0),
    (ROBOT_VUI_API_ID_GETBRIGHTNESS, 0),
];

/// `vui` 服务的类型化异步接口。
#[derive(Clone)]
pub struct VuiClient<T = RpcClient> {
    rpc: T,
}

impl VuiClient<RpcClient> {
    /// 以 C++ 默认优先级连接并注册服务 API ID。
    pub async fn connect(factory: &crate::transport::ChannelFactory) -> Result<Self> {
        Ok(Self::new(
            RpcClient::connect(factory, SERVICE_NAME, API_VERSION, API_IDS.iter().copied()).await?,
        ))
    }
}

impl<T: ClientTransport> VuiClient<T> {
    pub fn new(rpc: T) -> Self {
        Self { rpc }
    }

    pub fn transport(&self) -> &T {
        &self.rpc
    }

    pub async fn set_switch(&self, enable: i32) -> Result<()> {
        self.rpc
            .call(
                ROBOT_VUI_API_ID_SETSWITCH,
                serde_json::json!({"enable": enable}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn get_switch(&self) -> Result<i32> {
        let response = self
            .rpc
            .call(ROBOT_VUI_API_ID_GETSWITCH, "{}".to_owned())
            .await?;
        crate::robot::response_field(&response, "enable")
    }

    pub async fn set_volume(&self, volume: i32) -> Result<()> {
        self.rpc
            .call(
                ROBOT_VUI_API_ID_SETVOLUME,
                serde_json::json!({"volume": volume}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn get_volume(&self) -> Result<i32> {
        let response = self
            .rpc
            .call(ROBOT_VUI_API_ID_GETVOLUME, "{}".to_owned())
            .await?;
        crate::robot::response_field(&response, "volume")
    }

    pub async fn set_brightness(&self, brightness: i32) -> Result<()> {
        self.rpc
            .call(
                ROBOT_VUI_API_ID_SETBRIGHTNESS,
                serde_json::json!({"brightness": brightness}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn get_brightness(&self) -> Result<i32> {
        let response = self
            .rpc
            .call(ROBOT_VUI_API_ID_GETBRIGHTNESS, "{}".to_owned())
            .await?;
        crate::robot::response_field(&response, "brightness")
    }
}

#[cfg(test)]
mod tests {
    use super::VuiClient;
    use crate::robot::test_support::MockTransport;
    #[tokio::test]
    async fn volume_and_brightness_keep_integer_wire_fields() {
        let rpc = MockTransport::default();
        let c = VuiClient::new(rpc.clone());
        c.set_volume(7).await.unwrap();
        rpc.assert_request(1003, Some(serde_json::json!({"volume":7})), false)
            .await;
        rpc.respond(Ok(r#"{"brightness":9}"#.into())).await;
        assert_eq!(c.get_brightness().await.unwrap(), 9);
        rpc.assert_request(1006, Some(serde_json::json!({})), false)
            .await;
    }

    #[tokio::test]
    async fn additional_cpp_wire_contracts() {
        let rpc = MockTransport::default();
        let c = VuiClient::new(rpc.clone());
        c.set_switch(2).await.unwrap();
        rpc.assert_request(1001, Some(serde_json::json!({"enable":2})), false)
            .await;
        c.set_brightness(9).await.unwrap();
        rpc.assert_request(1005, Some(serde_json::json!({"brightness":9})), false)
            .await;
        rpc.respond(Ok(serde_json::json!({"enable":2}).to_string()))
            .await;
        assert_eq!(c.get_switch().await.unwrap(), 2);
        rpc.assert_request(1002, Some(serde_json::json!({})), false)
            .await;
        rpc.respond(Ok(serde_json::json!({"volume":8}).to_string()))
            .await;
        assert_eq!(c.get_volume().await.unwrap(), 8);
        rpc.assert_request(1004, Some(serde_json::json!({})), false)
            .await;
    }
}
