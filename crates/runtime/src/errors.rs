use thiserror::Error;

pub type Result<T> = std::result::Result<T, RuntimeError>;

#[derive(Debug, Error)]
pub enum RuntimeError {
    #[error("Bollard error: {0}")]
    BollardError(#[from] bollard::errors::Error),
    #[error("Docker not available")]
    DockerNotAvailable,
    #[error("Empty collection of processes provided")]
    EmptyProcessCollection,
    #[error("Failed to create process: fork failed")]
    ForkFailed,
    #[error("IO Error: {0}")]
    IoError(#[from] std::io::Error),
    #[error("Invalid C string: {0}")]
    NulError(#[from] std::ffi::NulError),
    #[error("Agent state lock was poisoned")]
    PoisonError,
    #[error("Failed to retrieve process state")]
    ProcessStateFailed,
    #[error("Resource error: {0}")]
    ResourceError(#[from] resource::errors::ResourceError),
    #[error("Failed to terminate process")]
    TerminationFailed,
    #[error("Unknown execution state")]
    UnknownExecutionState,
    #[error("Unknown execution status")]
    UnknownExecutionStatus,
    #[error("Wait operation failed")]
    WaitFailed,
    #[error("Workload not found: {0}")]
    WorkloadNotFound(String),
}
