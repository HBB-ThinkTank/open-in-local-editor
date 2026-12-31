//! Shared Native Messaging manifest format and browser identities.

use serde_json::{json, Value};
use std::path::Path;

pub const HOST_NAME: &str = "com.hbb.open_in_local_editor";
pub const CHROMIUM_ID: &str = "mdgcgdopdeekbdinnbpjpchjhgebgjhl";
pub const GECKO_ID: &str = "open-in-local-editor@hbb-thinktank";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Browser {
    Chrome,
    Edge,
    Firefox,
}

impl Browser {
    pub fn parse(name: &str) -> Option<Self> {
        // Accept only explicitly supported browser names.
        match name {
            "chrome" => Some(Self::Chrome),
            "edge" => Some(Self::Edge),
            "firefox" => Some(Self::Firefox),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        // Use stable directory names independent of the platform.
        match self {
            Self::Chrome => "chrome",
            Self::Edge => "edge",
            Self::Firefox => "firefox",
        }
    }
}

pub fn manifest(browser: Browser, executable: &Path) -> Result<Value, &'static str> {
    // Require an absolute, Unicode-representable executable path.
    let path = executable.to_str().filter(|_| executable.is_absolute())
        .ok_or("Invalid executable path")?;
    let mut value = json!({
        "name": HOST_NAME,
        "description": "Open in Local Editor Native Host",
        "path": path,
        "type": "stdio"
    });

    // The browser families use distinct, mutually exclusive allow-list fields.
    match browser {
        Browser::Firefox => value["allowed_extensions"] = json!([GECKO_ID]),
        _ => value["allowed_origins"] = json!([format!("chrome-extension://{CHROMIUM_ID}/")]),
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn executable() -> PathBuf {
        // Construct a native absolute path without requiring an existing file.
        #[cfg(windows)]
        let path = r"C:\Program Files\Open in Local Editor\host.exe";
        #[cfg(not(windows))]
        let path = "/home/user/Open in Local Editor/host";
        PathBuf::from(path)
    }

    #[test]
    fn manifests_use_exact_browser_allow_lists() {
        // Chromium browsers share an origin; Firefox uses its declared add-on ID.
        for browser in [Browser::Chrome, Browser::Edge, Browser::Firefox] {
            let path = executable();
            let value = manifest(browser, &path).unwrap();
            assert_eq!(value["name"], HOST_NAME);
            assert_eq!(value["type"], "stdio");
            assert_eq!(value["path"], path.to_str().unwrap());
            if browser == Browser::Firefox {
                assert_eq!(value["allowed_extensions"], json!([GECKO_ID]));
                assert!(value.get("allowed_origins").is_none());
            } else {
                assert_eq!(value["allowed_origins"], json!([format!("chrome-extension://{CHROMIUM_ID}/")]));
                assert!(value.get("allowed_extensions").is_none());
            }
        }
    }

    #[test]
    fn rejects_relative_executables_and_unknown_browsers() {
        // No arbitrary browser registry locations or relative executables.
        assert!(manifest(Browser::Chrome, Path::new("host.exe")).is_err());
        assert!(Browser::parse("unknown").is_none());
        assert_eq!(Browser::parse("edge"), Some(Browser::Edge));
    }
}
