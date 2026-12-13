//! 与上游 C++ IDL 一致的 DDS 消息声明。
//! 使用 `python3 bin/generate_idl.py --cpp ../unitree_sdk2` 重新生成。

const REQUEST_HEADER_INFO: &[u8] = include_bytes!("metadata/api/RequestHeader.info.bin");
const REQUEST_HEADER_MAP: &[u8] = include_bytes!("metadata/api/RequestHeader.map.bin");

/// `unitree_api::msg::dds_::RequestHeader_`，来源：`include/unitree/robot/internal/internal_idl_decl/RequestHeader_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct RequestHeader {
    pub identity: crate::protocol::idl::api::RequestIdentity,
    pub lease: crate::protocol::idl::api::RequestLease,
    pub policy: crate::protocol::idl::api::RequestPolicy,
}

crate::impl_dds_type!(
    RequestHeader, NativeRequestHeader, "unitree_api::msg::dds_::RequestHeader_", REQUEST_HEADER_INFO, REQUEST_HEADER_MAP, {
        identity: crate::protocol::idl::api::RequestIdentity,
        lease: crate::protocol::idl::api::RequestLease,
        policy: crate::protocol::idl::api::RequestPolicy,
    }
);

const REQUEST_IDENTITY_INFO: &[u8] = include_bytes!("metadata/api/RequestIdentity.info.bin");
const REQUEST_IDENTITY_MAP: &[u8] = include_bytes!("metadata/api/RequestIdentity.map.bin");

/// `unitree_api::msg::dds_::RequestIdentity_`，来源：`include/unitree/robot/internal/internal_idl_decl/RequestIdentity_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct RequestIdentity {
    pub id: i64,
    pub api_id: i64,
}

crate::impl_dds_type!(
    RequestIdentity, NativeRequestIdentity, "unitree_api::msg::dds_::RequestIdentity_", REQUEST_IDENTITY_INFO, REQUEST_IDENTITY_MAP, {
        id: i64,
        api_id: i64,
    }
);

const REQUEST_LEASE_INFO: &[u8] = include_bytes!("metadata/api/RequestLease.info.bin");
const REQUEST_LEASE_MAP: &[u8] = include_bytes!("metadata/api/RequestLease.map.bin");

/// `unitree_api::msg::dds_::RequestLease_`，来源：`include/unitree/robot/internal/internal_idl_decl/RequestLease_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct RequestLease {
    pub id: i64,
}

crate::impl_dds_type!(
    RequestLease, NativeRequestLease, "unitree_api::msg::dds_::RequestLease_", REQUEST_LEASE_INFO, REQUEST_LEASE_MAP, {
        id: i64,
    }
);

const REQUEST_POLICY_INFO: &[u8] = include_bytes!("metadata/api/RequestPolicy.info.bin");
const REQUEST_POLICY_MAP: &[u8] = include_bytes!("metadata/api/RequestPolicy.map.bin");

/// `unitree_api::msg::dds_::RequestPolicy_`，来源：`include/unitree/robot/internal/internal_idl_decl/RequestPolicy_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct RequestPolicy {
    pub priority: i32,
    pub noreply: bool,
}

crate::impl_dds_type!(
    RequestPolicy, NativeRequestPolicy, "unitree_api::msg::dds_::RequestPolicy_", REQUEST_POLICY_INFO, REQUEST_POLICY_MAP, {
        priority: i32,
        noreply: bool,
    }
);

const REQUEST_INFO: &[u8] = include_bytes!("metadata/api/Request.info.bin");
const REQUEST_MAP: &[u8] = include_bytes!("metadata/api/Request.map.bin");

/// `unitree_api::msg::dds_::Request_`，来源：`include/unitree/robot/internal/internal_idl_decl/Request_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Request {
    pub header: crate::protocol::idl::api::RequestHeader,
    pub parameter: String,
    pub binary: Vec<u8>,
}

crate::impl_dds_type!(
    Request, NativeRequest, "unitree_api::msg::dds_::Request_", REQUEST_INFO, REQUEST_MAP, {
        header: crate::protocol::idl::api::RequestHeader,
        parameter: String,
        binary: Vec<u8>,
    }
);

const RESPONSE_HEADER_INFO: &[u8] = include_bytes!("metadata/api/ResponseHeader.info.bin");
const RESPONSE_HEADER_MAP: &[u8] = include_bytes!("metadata/api/ResponseHeader.map.bin");

/// `unitree_api::msg::dds_::ResponseHeader_`，来源：`include/unitree/robot/internal/internal_idl_decl/ResponseHeader_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ResponseHeader {
    pub identity: crate::protocol::idl::api::RequestIdentity,
    pub status: crate::protocol::idl::api::ResponseStatus,
}

crate::impl_dds_type!(
    ResponseHeader, NativeResponseHeader, "unitree_api::msg::dds_::ResponseHeader_", RESPONSE_HEADER_INFO, RESPONSE_HEADER_MAP, {
        identity: crate::protocol::idl::api::RequestIdentity,
        status: crate::protocol::idl::api::ResponseStatus,
    }
);

const RESPONSE_STATUS_INFO: &[u8] = include_bytes!("metadata/api/ResponseStatus.info.bin");
const RESPONSE_STATUS_MAP: &[u8] = include_bytes!("metadata/api/ResponseStatus.map.bin");

/// `unitree_api::msg::dds_::ResponseStatus_`，来源：`include/unitree/robot/internal/internal_idl_decl/ResponseStatus_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ResponseStatus {
    pub code: i32,
}

crate::impl_dds_type!(
    ResponseStatus, NativeResponseStatus, "unitree_api::msg::dds_::ResponseStatus_", RESPONSE_STATUS_INFO, RESPONSE_STATUS_MAP, {
        code: i32,
    }
);

const RESPONSE_INFO: &[u8] = include_bytes!("metadata/api/Response.info.bin");
const RESPONSE_MAP: &[u8] = include_bytes!("metadata/api/Response.map.bin");

/// `unitree_api::msg::dds_::Response_`，来源：`include/unitree/robot/internal/internal_idl_decl/Response_.hpp`。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Response {
    pub header: crate::protocol::idl::api::ResponseHeader,
    pub data: String,
    pub binary: Vec<u8>,
}

crate::impl_dds_type!(
    Response, NativeResponse, "unitree_api::msg::dds_::Response_", RESPONSE_INFO, RESPONSE_MAP, {
        header: crate::protocol::idl::api::ResponseHeader,
        data: String,
        binary: Vec<u8>,
    }
);

#[cfg(test)]
mod tests {
    use super::Request;
    use super::RequestHeader;
    use super::RequestIdentity;
    use super::RequestLease;
    use super::RequestPolicy;
    use super::Response;
    use super::ResponseHeader;
    use super::ResponseStatus;
    use crate::protocol::idl::test_support::Sample;
    use crate::protocol::idl::test_support::check;

    impl Sample for RequestHeader {
        fn sample(seed: &mut u64) -> Self {
            Self {
                identity: Sample::sample(seed),
                lease: Sample::sample(seed),
                policy: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn request_header_cpp_wire_contract() {
        check::<RequestHeader>(
            "unitree_api::msg::dds_::RequestHeader_",
            include_bytes!("fixtures/api/RequestHeader.cdr"),
        );
    }

    impl Sample for RequestIdentity {
        fn sample(seed: &mut u64) -> Self {
            Self {
                id: Sample::sample(seed),
                api_id: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn request_identity_cpp_wire_contract() {
        check::<RequestIdentity>(
            "unitree_api::msg::dds_::RequestIdentity_",
            include_bytes!("fixtures/api/RequestIdentity.cdr"),
        );
    }

    impl Sample for RequestLease {
        fn sample(seed: &mut u64) -> Self {
            Self {
                id: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn request_lease_cpp_wire_contract() {
        check::<RequestLease>(
            "unitree_api::msg::dds_::RequestLease_",
            include_bytes!("fixtures/api/RequestLease.cdr"),
        );
    }

    impl Sample for RequestPolicy {
        fn sample(seed: &mut u64) -> Self {
            Self {
                priority: Sample::sample(seed),
                noreply: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn request_policy_cpp_wire_contract() {
        check::<RequestPolicy>(
            "unitree_api::msg::dds_::RequestPolicy_",
            include_bytes!("fixtures/api/RequestPolicy.cdr"),
        );
    }

    impl Sample for Request {
        fn sample(seed: &mut u64) -> Self {
            Self {
                header: Sample::sample(seed),
                parameter: Sample::sample(seed),
                binary: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn request_cpp_wire_contract() {
        check::<Request>(
            "unitree_api::msg::dds_::Request_",
            include_bytes!("fixtures/api/Request.cdr"),
        );
    }

    impl Sample for ResponseHeader {
        fn sample(seed: &mut u64) -> Self {
            Self {
                identity: Sample::sample(seed),
                status: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn response_header_cpp_wire_contract() {
        check::<ResponseHeader>(
            "unitree_api::msg::dds_::ResponseHeader_",
            include_bytes!("fixtures/api/ResponseHeader.cdr"),
        );
    }

    impl Sample for ResponseStatus {
        fn sample(seed: &mut u64) -> Self {
            Self {
                code: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn response_status_cpp_wire_contract() {
        check::<ResponseStatus>(
            "unitree_api::msg::dds_::ResponseStatus_",
            include_bytes!("fixtures/api/ResponseStatus.cdr"),
        );
    }

    impl Sample for Response {
        fn sample(seed: &mut u64) -> Self {
            Self {
                header: Sample::sample(seed),
                data: Sample::sample(seed),
                binary: Sample::sample(seed),
            }
        }
    }

    #[test]
    fn response_cpp_wire_contract() {
        check::<Response>(
            "unitree_api::msg::dds_::Response_",
            include_bytes!("fixtures/api/Response.cdr"),
        );
    }

    #[tokio::test]
    async fn cpp_metadata_creates_native_topics() {
        let factory =
            crate::transport::test_support::factory(221, crate::transport::ChannelQos::default())
                .await;
        crate::protocol::idl::test_support::native_roundtrip::<RequestHeader>(
            &factory,
            "sdk2_schema_api_RequestHeader",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<RequestIdentity>(
            &factory,
            "sdk2_schema_api_RequestIdentity",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<RequestLease>(
            &factory,
            "sdk2_schema_api_RequestLease",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<RequestPolicy>(
            &factory,
            "sdk2_schema_api_RequestPolicy",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<Request>(
            &factory,
            "sdk2_schema_api_Request",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<ResponseHeader>(
            &factory,
            "sdk2_schema_api_ResponseHeader",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<ResponseStatus>(
            &factory,
            "sdk2_schema_api_ResponseStatus",
        )
        .await;
        crate::protocol::idl::test_support::native_roundtrip::<Response>(
            &factory,
            "sdk2_schema_api_Response",
        )
        .await;
        factory.close().await.unwrap();
    }
}
