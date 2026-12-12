//! Debic's reusable core library.
//!
//! This crate intentionally provides only a small foundation. It does not
//! install packages, extract package payloads, or execute package scripts.

mod archive;
mod error;
mod host;
mod path_guard;

pub use archive::{DebArchive, DebArchiveMember};
pub use error::DebicError;
pub use host::distribution_id;
pub use path_guard::validate_archive_path;

/// The current scaffold version. Keep this in sync with the workspace version
/// until project-wide version management is introduced.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
