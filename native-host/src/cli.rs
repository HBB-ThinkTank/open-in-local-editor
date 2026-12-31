//! Explicit local administrative commands, separate from Native Messaging.

use std::{ffi::OsString, io};

pub fn run(args: &[OsString]) -> Option<io::Result<()>> {
    // Browser-supplied origin and parent-window arguments are not CLI commands.
    let command = args.first()?.to_str()?;
    match command {
        "--version" if args.len() == 1 => {
            println!("Open in Local Editor {}", env!("CARGO_PKG_VERSION"));
            Some(Ok(()))
        }
        "--help" if args.len() == 1 => {
            println!("Usage: open-in-local-editor-host [--install|--uninstall|--status] <chrome|edge|firefox>");
            println!("       open-in-local-editor-host --version");
            Some(Ok(()))
        }
        "--install" | "--uninstall" | "--status" => {
            // Require one explicit supported browser; never install for all implicitly.
            let browser = args.get(1).and_then(|s| s.to_str()).and_then(crate::registration::Browser::parse);
            if args.len() != 2 || browser.is_none() {
                return Some(Err(io::Error::new(io::ErrorKind::InvalidInput, "Specify exactly one browser: chrome, edge or firefox")));
            }
            #[cfg(windows)]
            {
                let browser = browser.unwrap();
                Some(match command {
                    "--install" => crate::platform::registration::install(browser),
                    "--uninstall" => crate::platform::registration::uninstall(browser),
                    _ => crate::platform::registration::status(browser),
                })
            }
            #[cfg(not(windows))]
            {
                Some(Err(io::Error::new(io::ErrorKind::Unsupported, "Registration is not implemented for this platform")))
            }
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn browser_arguments_do_not_trigger_administration() {
        // Native Messaging must keep its framed stdout even with browser arguments.
        assert!(run(&[]).is_none());
        assert!(run(&["chrome-extension://example/".into(), "--parent-window=0".into()]).is_none());
        assert!(run(&["--parent-window=0".into()]).is_none());
        assert!(run(&["--install".into()]).unwrap().is_err());
        assert!(run(&["--uninstall".into(), "unknown".into()]).unwrap().is_err());
    }
}
