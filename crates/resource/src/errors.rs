use thiserror::Error;

pub type Result<T> = std::result::Result<T, ResourceError>;

#[derive(Debug, Error)]
pub enum ResourceError {
    #[error("Invalid C string: {0}")]
    NulError(#[from] std::ffi::NulError),
}
