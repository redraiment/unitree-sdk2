//! DDS message declarations matching the upstream C++ IDL.
//! Regenerate with `python3 scripts/generate_idl.py --cpp ../unitree_sdk2`.

const REQUEST_HEADER_INFO: &[u8] = include_bytes!("metadata/api/RequestHeader.info.bin");
const REQUEST_HEADER_MAP: &[u8] = include_bytes!("metadata/api/RequestHeader.map.bin");

/// `unitree_api::msg::dds_::RequestHeader_` from `include/unitree/robot/internal/internal_idl_decl/RequestHeader_.hpp`.
#[derive(Clone, Debug, PartialEq, Default, cyclonedds::DdsTypeDerive)]
#[dds_typename("unitree_api::msg::dds_::RequestHeader_")]
#[dds_type_metadata(info = "REQUEST_HEADER_INFO", map = "REQUEST_HEADER_MAP")]
pub struct RequestHeader {
    pub identity: crate::idl::api::RequestIdentity,
    pub lease: crate::idl::api::RequestLease,
    pub policy: crate::idl::api::RequestPolicy,
}

const REQUEST_IDENTITY_INFO: &[u8] = include_bytes!("metadata/api/RequestIdentity.info.bin");
const REQUEST_IDENTITY_MAP: &[u8] = include_bytes!("metadata/api/RequestIdentity.map.bin");

/// `unitree_api::msg::dds_::RequestIdentity_` from `include/unitree/robot/internal/internal_idl_decl/RequestIdentity_.hpp`.
#[derive(Clone, Debug, PartialEq, Default, cyclonedds::DdsTypeDerive)]
#[dds_typename("unitree_api::msg::dds_::RequestIdentity_")]
#[dds_type_metadata(info = "REQUEST_IDENTITY_INFO", map = "REQUEST_IDENTITY_MAP")]
pub struct RequestIdentity {
    pub id: i64,
    pub api_id: i64,
}

const REQUEST_LEASE_INFO: &[u8] = include_bytes!("metadata/api/RequestLease.info.bin");
const REQUEST_LEASE_MAP: &[u8] = include_bytes!("metadata/api/RequestLease.map.bin");

/// `unitree_api::msg::dds_::RequestLease_` from `include/unitree/robot/internal/internal_idl_decl/RequestLease_.hpp`.
#[derive(Clone, Debug, PartialEq, Default, cyclonedds::DdsTypeDerive)]
#[dds_typename("unitree_api::msg::dds_::RequestLease_")]
#[dds_type_metadata(info = "REQUEST_LEASE_INFO", map = "REQUEST_LEASE_MAP")]
pub struct RequestLease {
    pub id: i64,
}

const REQUEST_POLICY_INFO: &[u8] = include_bytes!("metadata/api/RequestPolicy.info.bin");
const REQUEST_POLICY_MAP: &[u8] = include_bytes!("metadata/api/RequestPolicy.map.bin");

/// `unitree_api::msg::dds_::RequestPolicy_` from `include/unitree/robot/internal/internal_idl_decl/RequestPolicy_.hpp`.
#[derive(Clone, Debug, PartialEq, Default, cyclonedds::DdsTypeDerive)]
#[dds_typename("unitree_api::msg::dds_::RequestPolicy_")]
#[dds_type_metadata(info = "REQUEST_POLICY_INFO", map = "REQUEST_POLICY_MAP")]
pub struct RequestPolicy {
    pub priority: i32,
    pub noreply: bool,
}

const REQUEST_INFO: &[u8] = include_bytes!("metadata/api/Request.info.bin");
const REQUEST_MAP: &[u8] = include_bytes!("metadata/api/Request.map.bin");

/// `unitree_api::msg::dds_::Request_` from `include/unitree/robot/internal/internal_idl_decl/Request_.hpp`.
#[derive(Clone, Debug, PartialEq, Default, cyclonedds::DdsTypeDerive)]
#[dds_typename("unitree_api::msg::dds_::Request_")]
#[dds_type_metadata(info = "REQUEST_INFO", map = "REQUEST_MAP")]
pub struct Request {
    pub header: crate::idl::api::RequestHeader,
    pub parameter: String,
    pub binary: Vec<u8>,
}

const RESPONSE_HEADER_INFO: &[u8] = include_bytes!("metadata/api/ResponseHeader.info.bin");
const RESPONSE_HEADER_MAP: &[u8] = include_bytes!("metadata/api/ResponseHeader.map.bin");

/// `unitree_api::msg::dds_::ResponseHeader_` from `include/unitree/robot/internal/internal_idl_decl/ResponseHeader_.hpp`.
#[derive(Clone, Debug, PartialEq, Default, cyclonedds::DdsTypeDerive)]
#[dds_typename("unitree_api::msg::dds_::ResponseHeader_")]
#[dds_type_metadata(info = "RESPONSE_HEADER_INFO", map = "RESPONSE_HEADER_MAP")]
pub struct ResponseHeader {
    pub identity: crate::idl::api::RequestIdentity,
    pub status: crate::idl::api::ResponseStatus,
}

const RESPONSE_STATUS_INFO: &[u8] = include_bytes!("metadata/api/ResponseStatus.info.bin");
const RESPONSE_STATUS_MAP: &[u8] = include_bytes!("metadata/api/ResponseStatus.map.bin");

/// `unitree_api::msg::dds_::ResponseStatus_` from `include/unitree/robot/internal/internal_idl_decl/ResponseStatus_.hpp`.
#[derive(Clone, Debug, PartialEq, Default, cyclonedds::DdsTypeDerive)]
#[dds_typename("unitree_api::msg::dds_::ResponseStatus_")]
#[dds_type_metadata(info = "RESPONSE_STATUS_INFO", map = "RESPONSE_STATUS_MAP")]
pub struct ResponseStatus {
    pub code: i32,
}

const RESPONSE_INFO: &[u8] = include_bytes!("metadata/api/Response.info.bin");
const RESPONSE_MAP: &[u8] = include_bytes!("metadata/api/Response.map.bin");

/// `unitree_api::msg::dds_::Response_` from `include/unitree/robot/internal/internal_idl_decl/Response_.hpp`.
#[derive(Clone, Debug, PartialEq, Default, cyclonedds::DdsTypeDerive)]
#[dds_typename("unitree_api::msg::dds_::Response_")]
#[dds_type_metadata(info = "RESPONSE_INFO", map = "RESPONSE_MAP")]
pub struct Response {
    pub header: crate::idl::api::ResponseHeader,
    pub data: String,
    pub binary: Vec<u8>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::idl::test_support::{Sample, check};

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
            crate::channel::test_support::factory(221, crate::channel::ChannelQos::default()).await;
        factory
            .publisher::<RequestHeader>("sdk2_schema_api_RequestHeader")
            .await
            .unwrap()
            .close()
            .await
            .unwrap();
        factory
            .publisher::<RequestIdentity>("sdk2_schema_api_RequestIdentity")
            .await
            .unwrap()
            .close()
            .await
            .unwrap();
        factory
            .publisher::<RequestLease>("sdk2_schema_api_RequestLease")
            .await
            .unwrap()
            .close()
            .await
            .unwrap();
        factory
            .publisher::<RequestPolicy>("sdk2_schema_api_RequestPolicy")
            .await
            .unwrap()
            .close()
            .await
            .unwrap();
        factory
            .publisher::<Request>("sdk2_schema_api_Request")
            .await
            .unwrap()
            .close()
            .await
            .unwrap();
        factory
            .publisher::<ResponseHeader>("sdk2_schema_api_ResponseHeader")
            .await
            .unwrap()
            .close()
            .await
            .unwrap();
        factory
            .publisher::<ResponseStatus>("sdk2_schema_api_ResponseStatus")
            .await
            .unwrap()
            .close()
            .await
            .unwrap();
        factory
            .publisher::<Response>("sdk2_schema_api_Response")
            .await
            .unwrap()
            .close()
            .await
            .unwrap();
        factory.close().await.unwrap();
    }
}
