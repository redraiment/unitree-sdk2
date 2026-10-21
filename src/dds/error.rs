//! Errors from the native DDS transport.

/// A fallible DDS operation.
pub type DdsResult<T> = Result<T, DdsError>;

/// A native return code or an invalid Rust-side transport argument.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DdsError {
    #[error("bad parameter: {0}")]
    BadParameter(String),
    #[error("DDS error code: {0}")]
    ReturnCode(i32),
    #[error("invalid entity handle: {0}")]
    InvalidEntity(i32),
    #[error("out of resources")]
    OutOfResources,
    #[error("operation timed out")]
    Timeout,
    #[error("unsupported: {0}")]
    Unsupported(String),
    #[error("precondition not met: {0}")]
    PreconditionNotMet(String),
    #[error("out of memory")]
    OutOfMemory,
    #[error("already deleted")]
    AlreadyDeleted,
    #[error("DDS: {0}")]
    Other(String),
}

impl From<i32> for DdsError {
    fn from(code: i32) -> Self {
        match code {
            0 => Self::Other("unexpected success-to-error conversion".into()),
            -2 => Self::Unsupported("feature unsupported".into()),
            -3 => Self::BadParameter("bad parameter".into()),
            -4 => Self::PreconditionNotMet("precondition not met".into()),
            -5 => Self::OutOfResources,
            -6 => Self::Other("not enabled".into()),
            -7 => Self::Unsupported("immutable policy".into()),
            -8 => Self::Unsupported("inconsistent policy".into()),
            -9 => Self::AlreadyDeleted,
            -10 => Self::Timeout,
            -11 => Self::Other("no data".into()),
            -12 => Self::Other("illegal operation".into()),
            -13 => Self::Other("not allowed by security".into()),
            _ => Self::ReturnCode(code),
        }
    }
}

impl DdsError {
    pub fn raw_code(&self) -> Option<i32> {
        match self {
            Self::ReturnCode(code) | Self::InvalidEntity(code) => Some(*code),
            Self::BadParameter(_) => Some(-3),
            Self::PreconditionNotMet(_) => Some(-4),
            Self::OutOfResources => Some(-5),
            Self::AlreadyDeleted => Some(-9),
            Self::Timeout => Some(-10),
            Self::Unsupported(_) | Self::OutOfMemory | Self::Other(_) => None,
        }
    }

    pub fn is_transient(&self) -> bool {
        matches!(
            self,
            Self::Timeout | Self::OutOfResources | Self::OutOfMemory | Self::ReturnCode(_)
        )
    }
}

pub(super) fn check(code: i32) -> DdsResult<()> {
    if code < 0 {
        Err(DdsError::from(code))
    } else {
        Ok(())
    }
}

pub(super) fn check_entity(handle: i32) -> DdsResult<i32> {
    if handle >= 0 {
        Ok(handle)
    } else {
        Err(DdsError::from(handle))
    }
}
