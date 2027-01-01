//! Operating-system adapters for the native host.
//!
//! Windows is implemented first. Linux and macOS will provide the same
//! interface before they are enabled for document opening.

#[cfg(windows)]
mod windows;

#[cfg(windows)]
pub use windows::{canonical_file_path, config_path, document_path, editor_document_path, editor_is_allowed, configurator_path};

// The graphical configurator can compile before the remaining platform adapters exist.
#[cfg(not(windows))]
pub fn config_path() -> Result<std::path::PathBuf, &'static str> {
    // No platform configuration is available on unsupported targets.
    Err("unsupported_platform")
}

#[cfg(windows)]
pub mod registration;
