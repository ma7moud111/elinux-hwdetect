use thiserror::Error;

/// The main error type for the `elinux-hwdetect` crate.
#[derive(Debug, Error)]
pub enum HwDetectError {
    /// An I/O error occurred while trying to read a file or directory.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// A parsing error occurred while interpreting file content.
    #[error("Parsing error: {0}")]
    Parse(String),

    /// The requested hardware information is not available on this system.
    #[error("Hardware detection not supported on this system: {0}")]
    NotSupported(String),

    /// A generic error for cases not covered by the above.
    #[error("An unexpected error occurred: {0}")]
    Other(String),
}

/// A convenient type alias for results in this crate.
pub type Result<T> = std::result::Result<T, HwDetectError>;
