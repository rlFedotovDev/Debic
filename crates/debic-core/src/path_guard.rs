use crate::DebicError;
use std::ffi::CString;
use std::path::{Component, Path};

#[cfg(target_os = "linux")]
extern "C" {
    fn debic_c_validate_relative_path(path: *const std::os::raw::c_char) -> std::os::raw::c_int;
}

/// Validate a path before it is ever considered for archive extraction.
///
/// This is only one part of safe extraction. Callers must still account for
/// symlinks, hard links, duplicate entries, permissions, and filesystem races.
pub fn validate_archive_path(path: &str) -> Result<(), DebicError> {
    let checked_path = path.strip_suffix('/').unwrap_or(path);
    let parsed = Path::new(checked_path);
    if checked_path.is_empty()
        || parsed.components().any(|component| !matches!(component, Component::Normal(_)))
    {
        return Err(DebicError::UnsafeArchivePath(path.to_owned()));
    }

    #[cfg(target_os = "linux")]
    {
        let c_path = CString::new(checked_path)
            .map_err(|_| DebicError::UnsafeArchivePath(path.to_owned()))?;
        // The C helper performs a second, narrow validation check. Rust's
        // validation above remains mandatory and is not delegated to FFI.
        let valid = unsafe { debic_c_validate_relative_path(c_path.as_ptr()) };
        if valid != 1 {
            return Err(DebicError::UnsafeArchivePath(path.to_owned()));
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_normal_relative_path() {
        assert!(validate_archive_path("usr/bin/example").is_ok());
        assert!(validate_archive_path("usr/share/example/").is_ok());
    }

    #[test]
    fn rejects_parent_traversal() {
        assert!(validate_archive_path("usr/../etc/passwd").is_err());
    }

    #[test]
    fn rejects_absolute_path() {
        assert!(validate_archive_path("/etc/passwd").is_err());
    }
}
