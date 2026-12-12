use std::fmt;
use std::io;

#[derive(Debug)]
pub enum DebicError {
    Io(io::Error),
    InvalidArchive(String),
    UnsafeArchivePath(String),
    NativeHelperUnavailable(&'static str),
}

impl fmt::Display for DebicError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "I/O error: {error}"),
            Self::InvalidArchive(message) => write!(formatter, "invalid Debian archive: {message}"),
            Self::UnsafeArchivePath(path) => write!(formatter, "unsafe archive path: {path}"),
            Self::NativeHelperUnavailable(helper) => write!(formatter, "native helper unavailable: {helper}"),
        }
    }
}

impl std::error::Error for DebicError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for DebicError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}
