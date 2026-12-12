//! B2 后置视频客户端。协议遵循 C++ SDK。

use crate::Result;
use crate::protocol::rpc::RpcClient;
use crate::robot::ClientTransport;

pub const SERVICE_NAME: &str = "back_videohub";
pub const API_VERSION: &str = "1.0.0.0";
pub const ROBOT_BACK_VIDEO_API_ID_GETIMAGESAMPLE: i32 = 1001;
pub const UT_ROBOT_BACK_VIDEO_ERR_COMM: i32 = 100;
pub const API_IDS: &[(i32, i32)] = &[(ROBOT_BACK_VIDEO_API_ID_GETIMAGESAMPLE, 0)];

/// `back_videohub` 服务的类型化异步接口。
#[derive(Clone)]
pub struct BackVideoClient<T = RpcClient> {
    rpc: T,
}

impl BackVideoClient<RpcClient> {
    /// 以 C++ 默认优先级连接并注册服务 API ID。
    pub async fn connect(factory: &crate::transport::ChannelFactory) -> Result<Self> {
        Ok(Self::new(
            RpcClient::connect(factory, SERVICE_NAME, API_VERSION, API_IDS.iter().copied()).await?,
        ))
    }
}

impl<T: ClientTransport> BackVideoClient<T> {
    pub fn new(rpc: T) -> Self {
        Self { rpc }
    }

    pub fn transport(&self) -> &T {
        &self.rpc
    }

    pub async fn get_image_sample(&self) -> Result<Vec<u8>> {
        self.rpc
            .call_binary(
                ROBOT_BACK_VIDEO_API_ID_GETIMAGESAMPLE,
                String::new(),
                Vec::new(),
            )
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::BackVideoClient;
    use super::ROBOT_BACK_VIDEO_API_ID_GETIMAGESAMPLE;
    use crate::robot::test_support::MockTransport;
    #[tokio::test]
    async fn image_sample_uses_binary_response() {
        let rpc = MockTransport::default();
        rpc.respond_binary(vec![0xff, 0xd8, 0xff]).await;
        assert_eq!(
            BackVideoClient::new(rpc.clone())
                .get_image_sample()
                .await
                .unwrap(),
            vec![0xff, 0xd8, 0xff]
        );
        let request = rpc.pop().await;
        assert_eq!(request.api_id, ROBOT_BACK_VIDEO_API_ID_GETIMAGESAMPLE);
        assert!(request.parameter.is_empty());
        assert!(request.binary.is_empty());
        assert!(request.binary_response);
    }
}
