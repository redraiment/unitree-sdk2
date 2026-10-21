//! Errors retain the SDK's numeric status codes for interoperability.

/// A fallible SDK operation.
pub type Result<T> = std::result::Result<T, Error>;

/// A transport, protocol, or remote API error.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("invalid JSON payload: {0}")]
    Json(#[from] serde_json::Error),
    #[error("DDS operation failed: {0}")]
    Dds(#[from] crate::dds::DdsError),
    #[error("background task failed: {0}")]
    Task(#[from] tokio::task::JoinError),
    #[error("invalid parameter: {0}")]
    InvalidParameter(String),
    #[error("the channel or client is closed")]
    Closed,
    #[error("API {0} is not registered")]
    ApiNotRegistered(i32),
    #[error("API {api_id} timed out")]
    Timeout { api_id: i32 },
    #[error("response API {actual} does not match request API {expected}")]
    ApiMismatch { expected: i32, actual: i64 },
    #[error("remote API returned status {0}")]
    Remote(i32),
    #[error("client API returned status {0}")]
    Client(i32),
    #[error("failed to send request: {0}")]
    Send(#[source] Box<Error>),
    #[error("invalid response data: {0}")]
    InvalidResponse(String),
}

impl Error {
    /// Numeric error returned by the upstream SDK, when it has an equivalent.
    pub fn code(&self) -> i32 {
        match self {
            Self::Send(_) => 3102,
            Self::ApiNotRegistered(_) => 3103,
            Self::Timeout { .. } => 3104,
            Self::ApiMismatch { .. } => 3105,
            Self::InvalidResponse(_) | Self::Json(_) => 3106,
            Self::Remote(code) | Self::Client(code) => *code,
            _ => 3001,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_upstream_error_codes() {
        assert_eq!(Error::ApiNotRegistered(1001).code(), 3103);
        assert_eq!(Error::Timeout { api_id: 1001 }.code(), 3104);
        assert_eq!(
            Error::ApiMismatch {
                expected: 1,
                actual: 2
            }
            .code(),
            3105
        );
        assert_eq!(Error::Remote(3206).code(), 3206);
    }
}
