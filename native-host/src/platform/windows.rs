//! Windows-specific configuration location and filesystem policy.

use crate::paths::windows as paths;
use std::{env, fs, path::{Component, Path, PathBuf, Prefix}};

pub fn config_path() -> Result<PathBuf, &'static str> {
    // Preserve the established per-user Windows configuration location.
    let base = env::var_os("LOCALAPPDATA").ok_or("configuration_missing")?;
    Ok(PathBuf::from(base).join("Open in Local Editor").join("config.json"))
}

pub fn document_path(url: &str) -> Result<PathBuf, &'static str> {
    // Convert a validated Windows file URL to a native path.
    paths::windows_file_path(url).map(PathBuf::from)
}

fn drive_path(path: &Path) -> bool {
    // Accept only ordinary absolute drive paths with safe components.
    let mut components = path.components();
    if !matches!(components.next(), Some(Component::Prefix(p)) if matches!(p.kind(), Prefix::Disk(_)))
        || !matches!(components.next(), Some(Component::RootDir))
    {
        return false;
    }
    components.all(|c| matches!(c, Component::Normal(n) if n.to_str().is_some_and(paths::valid_component)))
}

pub fn canonical_file_path(path: &Path) -> Result<PathBuf, &'static str> {
    // Resolve links and reparse points, rejecting resolved device and UNC paths.
    if !drive_path(path) {
        return Err("invalid_path");
    }
    let canonical = fs::canonicalize(path).map_err(|_| "file_unavailable")?;
    let mut components = canonical.components();
    match components.next() {
        Some(Component::Prefix(p)) if matches!(p.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)) => {},
        // Mapped network drives may resolve to UNC paths. Fail closed for now.
        _ => return Err("unsupported_resolved_path"),
    }
    if !matches!(components.next(), Some(Component::RootDir))
        || !components.all(|c| matches!(c, Component::Normal(n) if n.to_str().is_some_and(paths::valid_component)))
    {
        return Err("invalid_path");
    }
    if !fs::metadata(&canonical).map_err(|_| "file_unavailable")?.is_file() {
        return Err("not_regular_file");
    }
    Ok(canonical)
}

pub fn editor_is_allowed(path: &Path) -> bool {
    // Only native EXEs are supported; reject common command interpreters and launchers.
    if !path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("exe")) {
        return false;
    }
    let name = path.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_ascii_lowercase();
    !matches!(name.as_str(), "" | "cmd" | "powershell" | "pwsh" | "wscript" | "cscript"
        | "mshta" | "rundll32" | "regsvr32" | "msiexec" | "python" | "pythonw"
        | "py" | "node" | "bash" | "sh" | "wsl" | "wt" | "explorer" | "forfiles"
        | "schtasks" | "reg" | "certutil")
}

