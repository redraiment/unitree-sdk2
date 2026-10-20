//! GO2 config client. Protocol follows the C++ SDK.

use crate::robots::ClientTransport;
use crate::{Result, rpc::RpcClient};

pub const SERVICE_NAME: &str = "config";
pub const API_VERSION: &str = "1.0.0.1";
pub const CONFIG_API_ID_SET: i32 = 1001;
pub const CONFIG_API_ID_GET: i32 = 1002;
pub const CONFIG_API_ID_DEL: i32 = 1003;
pub const CONFIG_API_ID_META: i32 = 1004;
pub const UT_CONFIG_ERR_PARAMETER: i32 = 8201;
pub const UT_CONFIG_ERR_NOT_FOUND: i32 = 8202;
pub const UT_CONFIG_ERR_NAME: i32 = 8203;
pub const UT_CONFIG_ERR_LIMITED: i32 = 8204;
pub const UT_CONFIG_ERR_LOCK: i32 = 8205;
pub const UT_CONFIG_ERR_LOAD_META: i32 = 8206;
pub const UT_CONFIG_ERR_SAVE_META: i32 = 8207;
pub const UT_CONFIG_ERR_TEMP_META: i32 = 8208;
pub const UT_CONFIG_ERR_FORMAL_META: i32 = 8209;
pub const UT_CONFIG_ERR_REMOVE_META: i32 = 8210;
pub const UT_CONFIG_ERR_LOAD_DATA: i32 = 8211;
pub const UT_CONFIG_ERR_SAVE_DATA: i32 = 8212;
pub const UT_CONFIG_ERR_TEMP_DATA: i32 = 8213;
pub const UT_CONFIG_ERR_FORMAL_DATA: i32 = 8214;
pub const UT_CONFIG_ERR_REMOVE_DATA: i32 = 8215;
pub const API_IDS: &[(i32, i32)] = &[
    (CONFIG_API_ID_SET, 0),
    (CONFIG_API_ID_GET, 0),
    (CONFIG_API_ID_DEL, 0),
    (CONFIG_API_ID_META, 0),
];

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ConfigMeta {
    pub name: String,
    #[serde(rename = "lastModified")]
    pub last_modified: String,
    #[serde(deserialize_with = "crate::json::deserialize_cpp_i32")]
    pub size: i32,
    #[serde(deserialize_with = "crate::json::deserialize_cpp_i32")]
    pub epoch: i32,
}
impl Default for ConfigMeta {
    fn default() -> Self {
        Self {
            name: String::new(),
            last_modified: String::new(),
            size: -1,
            epoch: -1,
        }
    }
}
/// Owned asynchronous subscription; dropping it releases the DDS reader.
pub struct ConfigSubscription {
    name: String,
    subscriber: crate::channel::ChannelSubscriber<crate::idl::go2::ConfigChangeStatus>,
}
impl ConfigSubscription {
    pub async fn recv(&self) -> Result<crate::idl::go2::ConfigChangeStatus> {
        loop {
            let change = self.subscriber.recv().await?;
            if change.name == self.name {
                return Ok(change);
            }
        }
    }
}

/// Typed asynchronous interface to the `config` service.
#[derive(Clone)]
pub struct ConfigClient<T = RpcClient> {
    rpc: T,
}

impl ConfigClient<RpcClient> {
    /// Connects and registers the service API IDs at the C++ default priority.
    pub async fn connect(factory: &crate::channel::ChannelFactory) -> Result<Self> {
        Ok(Self::new(
            RpcClient::connect(factory, SERVICE_NAME, API_VERSION, API_IDS.iter().copied()).await?,
        ))
    }
}

impl<T: ClientTransport> ConfigClient<T> {
    pub fn new(rpc: T) -> Self {
        Self { rpc }
    }

    pub fn transport(&self) -> &T {
        &self.rpc
    }

    pub async fn set(&self, name: &str, content: &str) -> Result<()> {
        self.rpc
            .call(
                CONFIG_API_ID_SET,
                serde_json::json!({"name": name, "content": content}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn get(&self, name: &str) -> Result<String> {
        let response = self
            .rpc
            .call(
                CONFIG_API_ID_GET,
                serde_json::json!({"name":name}).to_string(),
            )
            .await?;
        crate::robots::response_field(&response, "content")
    }

    pub async fn delete(&self, name: &str) -> Result<()> {
        self.rpc
            .call(
                CONFIG_API_ID_DEL,
                serde_json::json!({"name": name}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn meta(&self, name: &str) -> Result<ConfigMeta> {
        let response = self
            .rpc
            .call(
                CONFIG_API_ID_META,
                serde_json::json!({"name":name}).to_string(),
            )
            .await?;
        crate::robots::response_object_field(&response, "meta")
    }

    /// Returns the nested metadata object as JSON, matching the C++ string overload.
    pub async fn meta_json(&self, name: &str) -> Result<String> {
        Ok(serde_json::to_string(&self.meta(name).await?)?)
    }

    /// Subscribes to changes for one configuration name. `recv` asynchronously skips other names.
    pub async fn subscribe_change_status(
        &self,
        factory: &crate::channel::ChannelFactory,
        name: impl Into<String>,
    ) -> Result<ConfigSubscription> {
        Ok(ConfigSubscription {
            name: name.into(),
            subscriber: factory
                .subscriber::<crate::idl::go2::ConfigChangeStatus>("rt/config_change_status")
                .await?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::robots::test_support::MockTransport;
    #[tokio::test]
    async fn metadata_unwraps_nested_object_and_content_keeps_unicode() {
        let rpc = MockTransport::default();
        let c = ConfigClient::new(rpc.clone());
        rpc.respond(Ok(
            r#"{"meta":{"name":"a","lastModified":"today","size":7,"epoch":2}}"#.into(),
        ))
        .await;
        assert_eq!(
            c.meta("a").await.unwrap(),
            ConfigMeta {
                name: "a".into(),
                last_modified: "today".into(),
                size: 7,
                epoch: 2
            }
        );
        rpc.assert_request(1004, Some(serde_json::json!({"name":"a"})), false)
            .await;
        c.set("中文", "line1\nline2").await.unwrap();
        rpc.assert_request(
            1001,
            Some(serde_json::json!({"name":"中文","content":"line1\nline2"})),
            false,
        )
        .await;
    }

    #[tokio::test]
    async fn additional_cpp_wire_contracts() {
        let rpc = MockTransport::default();
        let c = ConfigClient::new(rpc.clone());
        rpc.respond(Ok(r#"{"content":"hello"}"#.into())).await;
        assert_eq!(c.get("a").await.unwrap(), "hello");
        rpc.assert_request(1002, Some(serde_json::json!({"name":"a"})), false)
            .await;
        c.delete("a").await.unwrap();
        rpc.assert_request(1003, Some(serde_json::json!({"name":"a"})), false)
            .await;
        rpc.respond(Ok(
            r#"{"meta":{"name":"a","lastModified":"today","size":7,"epoch":2}}"#.into(),
        ))
        .await;
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&c.meta_json("a").await.unwrap()).unwrap(),
            serde_json::json!({"name":"a","lastModified":"today","size":7,"epoch":2})
        );
        rpc.assert_request(1004, Some(serde_json::json!({"name":"a"})), false)
            .await;
    }

    #[tokio::test]
    async fn metadata_string_drops_unknown_fields_after_cpp_numeric_casts() {
        let rpc = MockTransport::default();
        let client = ConfigClient::new(rpc.clone());
        rpc.respond(Ok(r#"{"extra":true,"meta":{"name":"a","lastModified":"today","size":7.9,"epoch":4294967297,"extra":"discarded"}}"#.into())).await;
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&client.meta_json("a").await.unwrap())
                .unwrap(),
            serde_json::json!({"name":"a","lastModified":"today","size":7,"epoch":1})
        );
        rpc.respond(Err(crate::Error::Remote(8202))).await;
        assert!(matches!(
            client.meta_json("missing").await,
            Err(crate::Error::Remote(8202))
        ));
    }

    #[tokio::test]
    async fn nested_metadata_requires_an_object() {
        let rpc = MockTransport::default();
        rpc.respond(Ok(r#"{"meta":["a","today",7,2]}"#.into()))
            .await;
        assert!(matches!(
            ConfigClient::new(rpc).meta("a").await,
            Err(crate::Error::Json(_))
        ));
    }
}
