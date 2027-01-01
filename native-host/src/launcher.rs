//! Shared request handling and direct editor launch.

use crate::{config::{load_config, allowed_document, validate_editor}, platform, protocol::{Operation, Response}};
use std::process::{Command, Stdio};

fn open_document(url: &str) -> Result<(), &'static str> {
    // Validate all input before launching anything.
    let requested = platform::document_path(url)?;
    let config = load_config()?;
    if !allowed_document(&requested, &config) {
        return Err("extension_not_allowed");
    }
    let document = platform::canonical_file_path(&requested)?;
    if !allowed_document(&document, &config) {
        return Err("extension_not_allowed");
    }

    // Translate the validated document into the platform's editor-facing syntax.
    let document_argument = platform::editor_document_path(&document)?;

    // The local user chooses the executable; no message may override it.
    let editor = validate_editor(&config.editor)?;

    // Launch directly with one file argument. Isolate the browser's protocol pipes.
    // Use the editor's directory rather than the untrusted document directory.
    let working_dir = editor.parent().ok_or("editor_invalid")?;
    Command::new(&editor)
        .arg(&document_argument)
        .current_dir(working_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "launch_failed")?;
    Ok(())
}

fn open_configurator() -> Result<(), &'static str> {
    // Launch only the trusted installation sibling, with no supplied arguments or shell.
    // Isolate protocol streams so the window cannot hold the browser connection open.
    let executable = platform::configurator_path()?;
    let working_dir = executable.parent().ok_or("configurator_unavailable")?;
    Command::new(&executable)
        .current_dir(working_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "configurator_launch_failed")?;
    Ok(())
}

pub fn handle(operation: Operation) -> Response {
    // A ping only checks transport availability and does not launch a process.
    match operation {
        Operation::Ping {} => Response::success("pong"),
        Operation::Configure {} => match open_configurator() {
            Ok(()) => Response::success("configurator_launched"),
            Err(code) => Response::error(code),
        },
        Operation::Open { url } => match open_document(&url) {
            Ok(()) => Response::success("launched"),
            Err(code) => Response::error(code),
        },
    }
}
