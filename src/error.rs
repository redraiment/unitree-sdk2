//! 错误保留 SDK 的数字状态码，以保证互操作性。

/// 可能失败的 SDK 操作。
pub type Result<T> = std::result::Result<T, Error>;

/// 传输、协议或远程 API 错误。
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("invalid JSON payload: {0}")]
    Json(#[from] serde_json::Error),
    #[error("transport operation failed: {0}")]
    Transport(#[from] crate::transport::TransportError),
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
    /// 若存在对应项，返回上游 SDK 的数字错误码。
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
    use super::Error;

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
