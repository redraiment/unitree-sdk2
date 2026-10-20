//! AS2 audio client. Protocol follows the C++ SDK.

use crate::robots::ClientTransport;
use crate::{Result, rpc::RpcClient};

pub const SERVICE_NAME: &str = "voice";
pub const API_VERSION: &str = "1.0.0.0";
pub const ROBOT_API_ID_AUDIO_TTS: i32 = 1001;
pub const ROBOT_API_ID_AUDIO_ASR: i32 = 1002;
pub const ROBOT_API_ID_AUDIO_START_PLAY: i32 = 1003;
pub const ROBOT_API_ID_AUDIO_STOP_PLAY: i32 = 1004;
pub const ROBOT_API_ID_AUDIO_GET_VOLUME: i32 = 1005;
pub const ROBOT_API_ID_AUDIO_SET_VOLUME: i32 = 1006;
pub const ROBOT_API_ID_AUDIO_SET_RGB_LED: i32 = 1010;
pub const UT_ROBOT_AUDIO_ERR_COMM: i32 = 100;
pub const API_IDS: &[(i32, i32)] = &[
    (ROBOT_API_ID_AUDIO_TTS, 0),
    (ROBOT_API_ID_AUDIO_ASR, 0),
    (ROBOT_API_ID_AUDIO_START_PLAY, 0),
    (ROBOT_API_ID_AUDIO_STOP_PLAY, 0),
    (ROBOT_API_ID_AUDIO_GET_VOLUME, 0),
    (ROBOT_API_ID_AUDIO_SET_VOLUME, 0),
    (ROBOT_API_ID_AUDIO_SET_RGB_LED, 0),
];

/// Typed asynchronous interface to the `voice` service.
#[derive(Clone)]
pub struct AudioClient<T = RpcClient> {
    rpc: T,
    tts_index: u32,
}

impl AudioClient<RpcClient> {
    /// Connects and registers the service API IDs at the C++ default priority.
    pub async fn connect(factory: &crate::channel::ChannelFactory) -> Result<Self> {
        Ok(Self::new(
            RpcClient::connect(factory, SERVICE_NAME, API_VERSION, API_IDS.iter().copied()).await?,
        ))
    }
}

impl<T: ClientTransport> AudioClient<T> {
    pub fn new(rpc: T) -> Self {
        Self { rpc, tts_index: 0 }
    }

    pub fn transport(&self) -> &T {
        &self.rpc
    }

    pub async fn tts_maker(&mut self, text: &str, speaker_id: i32) -> Result<()> {
        let index = self.tts_index as i32;
        self.tts_index = self.tts_index.wrapping_add(1);
        // The C++ parameter stores a uint16_t speaker ID and an int32_t index.
        let parameter =
            serde_json::json!({"index": index, "speaker_id": speaker_id as u16, "text": text})
                .to_string();
        self.rpc
            .call(ROBOT_API_ID_AUDIO_TTS, parameter)
            .await
            .map(|_| ())
    }

    pub async fn get_volume(&self) -> Result<u8> {
        let response = self
            .rpc
            .call(ROBOT_API_ID_AUDIO_GET_VOLUME, String::new())
            .await?;
        let volume: i32 = crate::robots::response_cpp_i32_field(&response, "volume")?;
        Ok(volume as u8)
    }

    pub async fn set_volume(&self, volume: u8) -> Result<()> {
        self.rpc
            .call(
                ROBOT_API_ID_AUDIO_SET_VOLUME,
                serde_json::json!({"volume": volume}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn led_control(&self, red: u8, green: u8, blue: u8) -> Result<()> {
        self.rpc
            .call(
                ROBOT_API_ID_AUDIO_SET_RGB_LED,
                serde_json::json!({"R": red, "G": green, "B": blue}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn play_stream(
        &self,
        app_name: &str,
        stream_id: &str,
        pcm_data: Vec<u8>,
    ) -> Result<()> {
        let parameter =
            serde_json::json!({"app_name": app_name, "stream_id": stream_id}).to_string();
        self.rpc
            .notify_with_binary(ROBOT_API_ID_AUDIO_START_PLAY, parameter, pcm_data)
            .await
    }

    /// Matches C++: waits for the RPC attempt, then reports success even when it failed.
    pub async fn play_stop(&self, app_name: &str) -> Result<()> {
        let parameter = serde_json::json!({"app_name": app_name}).to_string();
        let _ = self.rpc.call(ROBOT_API_ID_AUDIO_STOP_PLAY, parameter).await;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::robots::test_support::MockTransport;
    #[tokio::test]
    async fn tts_counter_casts_and_binary_audio_match_cpp() {
        let rpc = MockTransport::default();
        let mut client = AudioClient::new(rpc.clone());
        client.tts_maker("hello\"世界", -1).await.unwrap();
        rpc.assert_request(
            1001,
            Some(serde_json::json!({"index":0,"speaker_id":65535,"text":"hello\"世界"})),
            false,
        )
        .await;
        client.tts_index = u32::MAX;
        client.tts_maker("next", 0).await.unwrap();
        rpc.assert_request(
            1001,
            Some(serde_json::json!({"index":-1,"speaker_id":0,"text":"next"})),
            false,
        )
        .await;
        assert_eq!(client.tts_index, 0);
        client
            .play_stream("app", "stream", vec![0, 255, 1])
            .await
            .unwrap();
        let request = rpc.pop().await;
        assert_eq!(request.api_id, 1003);
        assert!(request.no_reply);
        assert_eq!(request.binary, vec![0, 255, 1]);
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&request.parameter).unwrap(),
            serde_json::json!({"app_name":"app","stream_id":"stream"})
        );
    }
    #[tokio::test]
    async fn play_stop_preserves_cpp_ignored_failure() {
        let rpc = MockTransport::default();
        rpc.respond(Err(crate::Error::Remote(9))).await;
        AudioClient::new(rpc).play_stop("app").await.unwrap();
    }

    #[tokio::test]
    async fn additional_cpp_wire_contracts() {
        let rpc = MockTransport::default();
        let c = AudioClient::new(rpc.clone());
        rpc.respond(Ok(serde_json::json!({"volume":-1}).to_string()))
            .await;
        assert_eq!(c.get_volume().await.unwrap(), 255);
        rpc.assert_request(1005, None, false).await;
        c.set_volume(255).await.unwrap();
        rpc.assert_request(1006, Some(serde_json::json!({"volume":255})), false)
            .await;
        c.led_control(0, 128, 255).await.unwrap();
        rpc.assert_request(
            1010,
            Some(serde_json::json!({"R":0,"G":128,"B":255})),
            false,
        )
        .await;
    }

    #[tokio::test]
    async fn volume_response_casts_to_int32_before_uint8() {
        let rpc = MockTransport::default();
        let client = AudioClient::new(rpc.clone());
        for (data, expected) in [
            (r#"{"volume":-1.75}"#, 255),
            (r#"{"volume":4294967297}"#, 1),
        ] {
            rpc.respond(Ok(data.into())).await;
            assert_eq!(client.get_volume().await.unwrap(), expected);
        }
    }
}
