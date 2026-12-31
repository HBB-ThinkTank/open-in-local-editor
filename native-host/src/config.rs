//! Shared, bounded local configuration loading.

use crate::{paths, platform};
use serde::Deserialize;
use std::{fs, io::Read, path::{Path, PathBuf}};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub editor: PathBuf,
    #[serde(default = "default_extensions")]
    extensions: Vec<String>,
}

fn default_extensions() -> Vec<String> {
    // Match the documented default file types.
    paths::DEFAULT_EXTENSIONS.iter().map(|s| s.to_string()).collect()
}

pub fn load_config() -> Result<Config, &'static str> {
    // The platform supplies the local configuration location.
    let path = platform::config_path()?;
    let file = fs::File::open(path).map_err(|_| "configuration_missing")?;
    let mut bytes = Vec::new();
    file.take(65_537).read_to_end(&mut bytes).map_err(|_| "configuration_invalid")?;
    parse_config(&bytes)
}

fn parse_config(bytes: &[u8]) -> Result<Config, &'static str> {
    // Validate the same bounded schema on every supported platform.
    if bytes.len() > 65_536 {
        return Err("configuration_invalid");
    }
    let config: Config = serde_json::from_slice(bytes).map_err(|_| "configuration_invalid")?;
    if config.extensions.is_empty() || config.extensions.len() > 128
        || !config.extensions.iter().all(|e| paths::valid_extension(e))
    {
        return Err("configuration_invalid");
    }
    Ok(config)
}

pub fn allowed_document(path: &Path, config: &Config) -> bool {
    // Check both the requested extension and the resolved file extension.
    path.extension().and_then(|e| e.to_str()).is_some_and(|e|
        config.extensions.iter().any(|allowed| allowed.eq_ignore_ascii_case(e)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_and_custom_extensions() {
        // Default extensions apply only when the user has not supplied a list.
        let defaults = parse_config(br#"{"editor":"editor.exe"}"#).unwrap();
        assert!(allowed_document(Path::new("example.HTML"), &defaults));
        assert!(!allowed_document(Path::new("example.exe"), &defaults));
        let custom = parse_config(br#"{"editor":"editor.exe","extensions":["xml"]}"#).unwrap();
        assert!(allowed_document(Path::new("example.XML"), &custom));
        assert!(!allowed_document(Path::new("example.html"), &custom));
    }

    #[test]
    fn rejects_invalid_configuration() {
        // Reject unknown keys, unsafe suffixes, empty lists and oversized input.
        for bytes in [
            br#"{"editor":"editor.exe","args":[]}"#.as_slice(),
            br#"{"editor":"editor.exe","extensions":["exe"]}"#.as_slice(),
            br#"{"editor":"editor.exe","extensions":[]}"#.as_slice(),
            br#"{}"#.as_slice(),
        ] {
            assert!(parse_config(bytes).is_err());
        }
        assert!(parse_config(&vec![b' '; 65_537]).is_err());
    }
}
