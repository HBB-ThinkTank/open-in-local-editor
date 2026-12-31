//! Local configuration, filesystem checks and direct editor launch.

use crate::{paths, protocol::{Operation, Response}};
use serde::Deserialize;
use std::{
    env, fs,
    io::Read,
    path::{Component, Path, PathBuf, Prefix},
    process::{Command, Stdio},
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    editor: PathBuf,
    #[serde(default = "default_extensions")]
    extensions: Vec<String>,
}

fn default_extensions() -> Vec<String> {
    // Match the documented default file types.
    paths::DEFAULT_EXTENSIONS.iter().map(|s| s.to_string()).collect()
}

fn load_config() -> Result<Config, &'static str> {
    // Read only a bounded, per-user configuration file, never browser-supplied settings.
    let base = env::var_os("LOCALAPPDATA").ok_or("configuration_missing")?;
    let path = PathBuf::from(base).join("Open in Local Editor").join("config.json");
    let file = fs::File::open(path).map_err(|_| "configuration_missing")?;
    let mut bytes = Vec::new();
    file.take(65_537).read_to_end(&mut bytes).map_err(|_| "configuration_invalid")?;
    if bytes.len() > 65_536 {
        return Err("configuration_invalid");
    }
    let config: Config = serde_json::from_slice(&bytes).map_err(|_| "configuration_invalid")?;
    if config.extensions.is_empty() || config.extensions.len() > 128
        || !config.extensions.iter().all(|e| paths::valid_extension(e))
    {
        return Err("configuration_invalid");
    }
    Ok(config)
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

fn canonical_drive_path(path: &Path) -> Result<PathBuf, &'static str> {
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

fn allowed_document(path: &Path, config: &Config) -> bool {
    // Check both the requested extension and the resolved file extension.
    path.extension().and_then(|e| e.to_str()).is_some_and(|e|
        config.extensions.iter().any(|allowed| allowed.eq_ignore_ascii_case(e)))
}

fn editor_is_allowed(path: &Path) -> bool {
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

fn open_document(url: &str) -> Result<(), &'static str> {
    // Validate all input before launching anything.
    let requested = PathBuf::from(paths::windows_file_path(url)?);
    let config = load_config()?;
    if !allowed_document(&requested, &config) {
        return Err("extension_not_allowed");
    }
    let document = canonical_drive_path(&requested)?;
    if !allowed_document(&document, &config) {
        return Err("extension_not_allowed");
    }

    // The local user chooses the executable; no message may override it.
    if !editor_is_allowed(&config.editor) {
        return Err("editor_invalid");
    }
    let editor = canonical_drive_path(&config.editor).map_err(|_| "editor_unavailable")?;
    if !editor_is_allowed(&editor) {
        return Err("editor_invalid");
    }

    // Launch directly with one file argument. Isolate the browser's protocol pipes.
    // Use the editor's directory rather than the untrusted document directory.
    let working_dir = editor.parent().ok_or("editor_invalid")?;
    Command::new(&editor)
        .arg(&document)
        .current_dir(working_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "launch_failed")?;
    Ok(())
}

pub fn handle(operation: Operation) -> Response {
    // A ping only checks transport availability and does not launch a process.
    match operation {
        Operation::Ping {} => Response::success("pong"),
        Operation::Open { url } => match open_document(&url) {
            Ok(()) => Response::success("launched"),
            Err(code) => Response::error(code),
        },
    }
}
