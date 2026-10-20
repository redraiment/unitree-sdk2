//! B2 back video client. Protocol follows the C++ SDK.

use crate::robots::ClientTransport;
use crate::{Result, rpc::RpcClient};

pub const SERVICE_NAME: &str = "back_videohub";
pub const API_VERSION: &str = "1.0.0.0";
pub const ROBOT_BACK_VIDEO_API_ID_GETIMAGESAMPLE: i32 = 1001;
pub const UT_ROBOT_BACK_VIDEO_ERR_COMM: i32 = 100;
pub const API_IDS: &[(i32, i32)] = &[(ROBOT_BACK_VIDEO_API_ID_GETIMAGESAMPLE, 0)];

/// Typed asynchronous interface to the `back_videohub` service.
#[derive(Clone)]
pub struct BackVideoClient<T = RpcClient> {
    rpc: T,
}

impl BackVideoClient<RpcClient> {
    /// Connects and registers the service API IDs at the C++ default priority.
    pub async fn connect(factory: &crate::channel::ChannelFactory) -> Result<Self> {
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
    use super::*;
    use crate::robots::test_support::MockTransport;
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
