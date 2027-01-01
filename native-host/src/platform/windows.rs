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

fn ordinary_drive_path(path: &Path) -> Result<PathBuf, &'static str> {
    // Convert only a validated drive prefix, never a UNC or device namespace.
    let mut components = path.components();
    let drive = match components.next() {
        Some(Component::Prefix(p)) => match p.kind() {
            Prefix::Disk(drive) | Prefix::VerbatimDisk(drive) => drive,
            _ => return Err("unsupported_resolved_path"),
        },
        _ => return Err("invalid_path"),
    };
    if !matches!(components.next(), Some(Component::RootDir)) {
        return Err("invalid_path");
    }

    // Rebuild using ordinary Windows syntax without changing the resolved components.
    let mut result = PathBuf::from(format!("{}:\\", drive as char));
    for component in components {
        match component {
            Component::Normal(name) if name.to_str().is_some_and(paths::valid_component) => {
                result.push(name);
            }
            _ => return Err("invalid_path"),
        }
    }
    Ok(result)
}

pub fn editor_document_path(canonical: &Path) -> Result<PathBuf, &'static str> {
    // Ensure the ordinary path still resolves to the same validated target.
    // Do not fall back to verbatim syntax, which can confuse editor plug-ins.
    let ordinary = ordinary_drive_path(canonical)?;
    if canonical_file_path(&ordinary)? != canonical {
        return Err("unsupported_resolved_path");
    }
    Ok(ordinary)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_verbatim_drive_paths_for_editors() {
        // Preserve Unicode, spaces, punctuation and the mapped drive letter.
        let ordinary = Path::new(r"K:\# Documents\日本語 äöü 100%.HTML");
        let verbatim = Path::new(r"\\?\K:\# Documents\日本語 äöü 100%.HTML");
        assert_eq!(ordinary_drive_path(verbatim).unwrap(), ordinary);
        assert_eq!(ordinary_drive_path(ordinary).unwrap(), ordinary);
    }

    #[test]
    fn rejects_unsafe_editor_path_conversions() {
        // Never translate remote, device or ambiguous components into ordinary paths.
        for path in [
            r"\\?\UNC\server\share\a.html",
            r"\\server\share\a.html",
            r"\\.\C:\a.html",
            r"\\?\C:\folder.\a.html",
            r"\\?\C:\a.html ",
            r"C:relative.html",
        ] {
            assert!(ordinary_drive_path(Path::new(path)).is_err(), "{path}");
        }
    }
}

pub fn registration_executable_path(path: &Path) -> Result<PathBuf, &'static str> {
    // Convert the running executable to ordinary drive syntax and verify its target.
    let ordinary = ordinary_drive_path(path)?;
    let canonical = canonical_file_path(&ordinary)?;
    editor_document_path(&canonical)
}

const CONFIGURATOR_NAME: &str = "open-in-local-editor-configurator.exe";

pub fn configurator_path() -> Result<PathBuf, &'static str> {
    // Derive the installation location from the running executable, never from browser data.
    let host = env::current_exe().map_err(|_| "configurator_unavailable")?;
    sibling_configurator_path(&host)
}

fn sibling_configurator_path(host: &Path) -> Result<PathBuf, &'static str> {
    // Require an existing regular sibling with the fixed name. Do not search PATH or other directories.
    let ordinary_host = registration_executable_path(host).map_err(|_| "configurator_unavailable")?;
    let canonical_host = canonical_file_path(&ordinary_host).map_err(|_| "configurator_unavailable")?;
    let parent = ordinary_host.parent().ok_or("configurator_unavailable")?;
    let candidate = parent.join(CONFIGURATOR_NAME);
    if !fs::symlink_metadata(&candidate).map_err(|_| "configurator_unavailable")?.file_type().is_file() {
        return Err("configurator_unavailable");
    }

    // Reject a resolved target outside the expected installation directory or with a different name.
    let canonical = canonical_file_path(&candidate).map_err(|_| "configurator_unavailable")?;
    let expected = canonical_host.parent().ok_or("configurator_unavailable")?.join(CONFIGURATOR_NAME);
    if canonical != expected {
        return Err("configurator_unavailable");
    }
    Ok(canonical)
}

#[cfg(test)]
mod configurator_tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn requires_exact_regular_configurator_sibling() {
        // Use inert files to test path selection without launching an executable.
        let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let directory = env::temp_dir().join(format!("oile-configurator-{}-{nonce}", std::process::id()));
        fs::create_dir(&directory).unwrap();
        let host = directory.join("open-in-local-editor-host.exe");
        let candidate = directory.join(CONFIGURATOR_NAME);
        fs::write(&host, b"test host").unwrap();
        fs::write(directory.join("other.exe"), b"not the configurator").unwrap();

        // Missing files, other executables and directories are never accepted as substitutes.
        assert_eq!(sibling_configurator_path(&host), Err("configurator_unavailable"));
        fs::create_dir(&candidate).unwrap();
        assert_eq!(sibling_configurator_path(&host), Err("configurator_unavailable"));
        fs::remove_dir(&candidate).unwrap();

        // Only the exact existing regular sibling may be selected.
        fs::write(&candidate, b"test configurator").unwrap();
        assert_eq!(sibling_configurator_path(&host).unwrap(), fs::canonicalize(&candidate).unwrap());
        fs::remove_dir_all(&directory).unwrap();
    }
}
