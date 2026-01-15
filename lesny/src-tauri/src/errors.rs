use std::fmt;

/// Custom error types for LESNY application
#[derive(Debug)]
pub enum LesnyError {
    /// Pandoc binary not found on system
    PandocNotFound,
    /// Pandoc execution failed
    PandocExecutionFailed(String),
    /// Invalid Pandoc version
    InvalidPandocVersion(String),
    /// Typst binary not found on system
    TypstNotFound,
    /// Typst execution failed
    TypstExecutionFailed(String),
    /// File system error (read/write)
    FileSystemError(String),
    /// IO error wrapper
    IoError(std::io::Error),
}

impl fmt::Display for LesnyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LesnyError::PandocNotFound => {
                write!(f, "Pandoc not found. Please install Pandoc from https://pandoc.org/installing.html")
            }
            LesnyError::PandocExecutionFailed(msg) => {
                write!(f, "Pandoc conversion failed: {}", msg)
            }
            LesnyError::InvalidPandocVersion(version) => {
                write!(f, "Unsupported Pandoc version: {}. Please update to the latest version.", version)
            }
            LesnyError::TypstNotFound => {
                write!(f, "Typst not found. Please install Typst from https://typst.app/")
            }
            LesnyError::TypstExecutionFailed(msg) => {
                write!(f, "Typst conversion failed: {}", msg)
            }
            LesnyError::FileSystemError(msg) => {
                write!(f, "File system error: {}", msg)
            }
            LesnyError::IoError(err) => {
                write!(f, "IO error: {}", err)
            }
        }
    }
}

impl std::error::Error for LesnyError {}

impl From<std::io::Error> for LesnyError {
    fn from(err: std::io::Error) -> Self {
        LesnyError::IoError(err)
    }
}

/// Convert LesnyError to a user-friendly string for Tauri commands
impl serde::Serialize for LesnyError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

pub type LesnyResult<T> = Result<T, LesnyError>;
