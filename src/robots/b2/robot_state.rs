//! B2 robot state client. Protocol follows the C++ SDK.

use crate::robots::ClientTransport;
use crate::{Result, rpc::RpcClient};

pub const SERVICE_NAME: &str = "robot_state";
pub const API_VERSION: &str = "1.0.0.2";
pub const ROBOT_STATE_API_ID_SERVICE_SWITCH: i32 = 1001;
pub const ROBOT_STATE_API_ID_SET_REPORT_FREQ: i32 = 1002;
pub const ROBOT_STATE_API_ID_SERVICE_LIST: i32 = 1003;
pub const ROBOT_STATE_API_ID_LOWPOWER_SWITCH: i32 = 1004;
pub const ROBOT_STATE_API_ID_LOWPOWER_STATUS: i32 = 1005;
pub const ROBOT_STATE_API_ID_GET_PKG_VERSION: i32 = 1006;
pub const UT_ROBOT_STATE_CLIENT_ERR_SERVICE_SWITCH: i32 = 5201;
pub const UT_ROBOT_STATE_CLIENT_ERR_SERVICE_PROTECTED: i32 = 5202;
pub const UT_ROBOT_STATE_CLIENT_ERR_LOWPOWER_SWITCH: i32 = 5203;
pub const UT_ROBOT_STATE_CLIENT_ERR_LOWPOWER_STATE: i32 = 5204;
pub const API_IDS: &[(i32, i32)] = &[
    (ROBOT_STATE_API_ID_SERVICE_SWITCH, 0),
    (ROBOT_STATE_API_ID_SET_REPORT_FREQ, 0),
    (ROBOT_STATE_API_ID_SERVICE_LIST, 0),
    (ROBOT_STATE_API_ID_LOWPOWER_SWITCH, 0),
    (ROBOT_STATE_API_ID_LOWPOWER_STATUS, 0),
    (ROBOT_STATE_API_ID_GET_PKG_VERSION, 0),
];

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ServiceState {
    pub name: String,
    #[serde(deserialize_with = "crate::json::deserialize_cpp_i32")]
    pub status: i32,
    #[serde(deserialize_with = "crate::json::deserialize_cpp_i32")]
    pub protect: i32,
}
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PackageVersion {
    #[serde(rename = "packageVersion")]
    pub package_version: String,
    #[serde(
        rename = "moduleVersionMap",
        default,
        deserialize_with = "crate::robots::deserialize_null_default"
    )]
    pub module_version_map: std::collections::BTreeMap<String, String>,
}

/// Typed asynchronous interface to the `robot_state` service.
#[derive(Clone)]
pub struct RobotStateClient<T = RpcClient> {
    rpc: T,
}

impl RobotStateClient<RpcClient> {
    /// Connects and registers the service API IDs at the C++ default priority.
    pub async fn connect(factory: &crate::channel::ChannelFactory) -> Result<Self> {
        Ok(Self::new(
            RpcClient::connect(factory, SERVICE_NAME, API_VERSION, API_IDS.iter().copied()).await?,
        ))
    }
}

impl<T: ClientTransport> RobotStateClient<T> {
    pub fn new(rpc: T) -> Self {
        Self { rpc }
    }

    pub fn transport(&self) -> &T {
        &self.rpc
    }

    pub async fn service_list(&self) -> Result<Vec<ServiceState>> {
        let response = self
            .rpc
            .call(ROBOT_STATE_API_ID_SERVICE_LIST, String::new())
            .await?;
        // FromAny(vector) treats null or an empty response as an empty collection;
        // each ServiceStateData element still requires a JSON object.
        let entries = serde_json::from_str::<
            Option<Vec<serde_json::Map<String, serde_json::Value>>>,
        >(if response.is_empty() {
            "null"
        } else {
            &response
        })?
        .unwrap_or_default();
        entries
            .into_iter()
            .map(|fields| Ok(serde_json::from_value(serde_json::Value::Object(fields))?))
            .collect()
    }

    /// Returns the new service status; protected services and invalid states use SDK error codes.
    pub async fn service_switch(&self, name: &str, switch: i32) -> Result<i32> {
        let response = self
            .rpc
            .call(
                ROBOT_STATE_API_ID_SERVICE_SWITCH,
                serde_json::json!({"name": name, "switch": switch}).to_string(),
            )
            .await?;
        #[derive(serde::Deserialize)]
        struct ServiceSwitchResponse {
            #[serde(rename = "name")]
            _name: String,
            #[serde(deserialize_with = "crate::json::deserialize_cpp_i32")]
            status: i32,
        }
        let status = crate::robots::response_object::<ServiceSwitchResponse>(&response)?.status;
        match status {
            0 | 1 => Ok(status),
            5 => Err(crate::Error::Client(5202)),
            _ => Err(crate::Error::Client(5201)),
        }
    }

    pub async fn set_report_freq(&self, interval: i32, duration: i32) -> Result<()> {
        self.rpc
            .call(
                ROBOT_STATE_API_ID_SET_REPORT_FREQ,
                serde_json::json!({"interval": interval, "duration": duration}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn low_power_switch(&self, switch: i32) -> Result<()> {
        self.rpc
            .call(
                ROBOT_STATE_API_ID_LOWPOWER_SWITCH,
                serde_json::json!({"switch": switch}).to_string(),
            )
            .await
            .map(|_| ())
    }

    pub async fn low_power_status(&self) -> Result<i32> {
        let response = self
            .rpc
            .call(ROBOT_STATE_API_ID_LOWPOWER_STATUS, String::new())
            .await?;
        crate::robots::response_cpp_i32_field(&response, "status")
    }

    pub async fn get_pkg_version(&self) -> Result<PackageVersion> {
        crate::robots::response_object(
            &self
                .rpc
                .call(ROBOT_STATE_API_ID_GET_PKG_VERSION, String::new())
                .await?,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::robots::test_support::MockTransport;
    #[tokio::test]
    async fn service_switch_maps_device_status_and_preserves_integer_switch() {
        for (status, expected) in [(0, 0), (1, 0), (5, 5202), (3, 5201)] {
            let rpc = MockTransport::default();
            rpc.respond(Ok(format!("{{\"name\":\"sport\",\"status\":{status}}}")))
                .await;
            let result = RobotStateClient::new(rpc.clone())
                .service_switch("sport", 2)
                .await;
            if expected == 0 {
                assert_eq!(result.unwrap(), status);
            } else {
                assert!(matches!(result,Err(crate::Error::Client(code)) if code==expected));
            }
            rpc.assert_request(
                1001,
                Some(serde_json::json!({"name":"sport","switch":2})),
                false,
            )
            .await;
        }
    }
    #[tokio::test]
    async fn report_frequency_is_json_string() {
        let rpc = MockTransport::default();
        RobotStateClient::new(rpc.clone())
            .set_report_freq(50, 1000)
            .await
            .unwrap();
        rpc.assert_request(
            1002,
            Some(serde_json::json!({"interval":50,"duration":1000})),
            false,
        )
        .await;
    }

    #[tokio::test]
    async fn additional_cpp_wire_contracts() {
        let rpc = MockTransport::default();
        let c = RobotStateClient::new(rpc.clone());
        rpc.respond(Ok(
            serde_json::json!([{"name":"sport","status":1,"protect":0}]).to_string(),
        ))
        .await;
        assert_eq!(
            c.service_list().await.unwrap(),
            vec![ServiceState {
                name: "sport".into(),
                status: 1,
                protect: 0
            }]
        );
        rpc.assert_request(1003, None, false).await;
        c.low_power_switch(2).await.unwrap();
        rpc.assert_request(1004, Some(serde_json::json!({"switch":2})), false)
            .await;
        rpc.respond(Ok(serde_json::json!({"status":1}).to_string()))
            .await;
        assert_eq!(c.low_power_status().await.unwrap(), 1);
        rpc.assert_request(1005, None, false).await;
        rpc.respond(Ok(
            r#"{"packageVersion":"v1","moduleVersionMap":{"a":"v2"}}"#.into(),
        ))
        .await;
        let v = c.get_pkg_version().await.unwrap();
        assert_eq!(v.package_version, "v1");
        assert_eq!(v.module_version_map["a"], "v2");
        rpc.assert_request(1006, None, false).await;
    }

    #[tokio::test]
    async fn service_responses_follow_cpp_numeric_and_required_field_rules() {
        let rpc = MockTransport::default();
        let client = RobotStateClient::new(rpc.clone());
        for response in ["null", ""] {
            rpc.respond(Ok(response.into())).await;
            assert!(client.service_list().await.unwrap().is_empty());
        }
        rpc.respond(Ok(
            r#"[{"name":"sport","status":1.9,"protect":4294967297,"extra":true}]"#.into(),
        ))
        .await;
        assert_eq!(
            client.service_list().await.unwrap(),
            vec![ServiceState {
                name: "sport".into(),
                status: 1,
                protect: 1,
            }]
        );
        rpc.respond(Ok(
            r#"{"name":"another service","status":1.9,"extra":true}"#.into(),
        ))
        .await;
        // C++ validates the returned name's type but does not compare its value.
        assert_eq!(client.service_switch("sport", 1).await.unwrap(), 1);
        for response in [
            r#"{"status":1}"#,
            r#"{"name":4,"status":1}"#,
            r#"{"name":"sport","status":true}"#,
        ] {
            rpc.respond(Ok(response.into())).await;
            assert!(matches!(
                client.service_switch("sport", 1).await,
                Err(crate::Error::Json(_))
            ));
        }
    }

    #[tokio::test]
    async fn remote_status_precedes_service_payload_decoding() {
        let rpc = MockTransport::default();
        let client = RobotStateClient::new(rpc.clone());
        rpc.respond(Err(crate::Error::Remote(5202))).await;
        assert!(matches!(
            client.service_switch("sport", 1).await,
            Err(crate::Error::Remote(5202))
        ));
        rpc.respond(Err(crate::Error::Remote(3108))).await;
        assert!(matches!(
            client.service_list().await,
            Err(crate::Error::Remote(3108))
        ));
    }

    #[tokio::test]
    async fn low_power_preserves_status_and_does_not_invent_local_errors() {
        let rpc = MockTransport::default();
        let client = RobotStateClient::new(rpc.clone());
        rpc.respond(Ok("unused non-JSON reply".into())).await;
        client.low_power_switch(-7).await.unwrap();
        rpc.assert_request(1004, Some(serde_json::json!({"switch":-7})), false)
            .await;
        rpc.respond(Ok(r#"{"status":-2.9}"#.into())).await;
        assert_eq!(client.low_power_status().await.unwrap(), -2);
        rpc.respond(Err(crate::Error::Remote(5203))).await;
        assert!(matches!(
            client.low_power_switch(1).await,
            Err(crate::Error::Remote(5203))
        ));
        rpc.respond(Err(crate::Error::Remote(5204))).await;
        assert!(matches!(
            client.low_power_status().await,
            Err(crate::Error::Remote(5204))
        ));
    }

    #[tokio::test]
    async fn package_map_accepts_null_or_absent_but_version_is_required() {
        let rpc = MockTransport::default();
        let client = RobotStateClient::new(rpc.clone());
        for response in [
            r#"{"packageVersion":"v1"}"#,
            r#"{"packageVersion":"v1","moduleVersionMap":null}"#,
        ] {
            rpc.respond(Ok(response.into())).await;
            let version = client.get_pkg_version().await.unwrap();
            assert_eq!(version.package_version, "v1");
            assert!(version.module_version_map.is_empty());
        }
        rpc.respond(Ok(r#"{"moduleVersionMap":{}}"#.into())).await;
        assert!(matches!(
            client.get_pkg_version().await,
            Err(crate::Error::Json(_))
        ));
    }

    #[tokio::test]
    async fn service_objects_reject_positional_json_arrays() {
        let rpc = MockTransport::default();
        let client = RobotStateClient::new(rpc.clone());
        rpc.respond(Ok(r#"["sport",1]"#.into())).await;
        assert!(matches!(
            client.service_switch("sport", 1).await,
            Err(crate::Error::Json(_))
        ));
        rpc.respond(Ok(r#"[["sport",1,0]]"#.into())).await;
        assert!(matches!(
            client.service_list().await,
            Err(crate::Error::Json(_))
        ));
    }
}
