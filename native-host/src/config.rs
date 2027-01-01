//! Shared, bounded local configuration loading.

use crate::{paths, platform};
use serde::{Deserialize, Serialize};
use std::{fs, io::Read, path::{Path, PathBuf}};

pub const MAX_CONFIG_BYTES: usize = 65_536;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub editor: PathBuf,
    #[serde(default = "default_extensions")]
    extensions: Vec<String>,
}

pub fn default_extensions() -> Vec<String> {
    // Match the documented default file types.
    paths::DEFAULT_EXTENSIONS.iter().map(|s| s.to_string()).collect()
}

pub fn load_config() -> Result<Config, &'static str> {
    // The platform supplies the local configuration location.
    let path = platform::config_path()?;
    let file = fs::File::open(path).map_err(|_| "configuration_missing")?;
    let mut bytes = Vec::new();
    file.take((MAX_CONFIG_BYTES + 1) as u64).read_to_end(&mut bytes).map_err(|_| "configuration_invalid")?;
    parse_config(&bytes)
}

pub fn parse_config(bytes: &[u8]) -> Result<Config, &'static str> {
    // Validate the same bounded schema on every supported platform.
    if bytes.len() > MAX_CONFIG_BYTES {
        return Err("configuration_invalid");
    }
    let config: Config = serde_json::from_slice(bytes).map_err(|_| "configuration_invalid")?;
    config.validate_extensions()?;
    Ok(config)
}

impl Config {
    pub fn new(editor: PathBuf, extensions: Vec<String>) -> Result<Self, &'static str> {
        // Use the same extension policy for local edits and parsed configuration.
        let config = Self { editor, extensions };
        config.validate_extensions()?;
        Ok(config)
    }

    pub fn extensions(&self) -> &[String] {
        // Expose the configured list without allowing unchecked mutation.
        &self.extensions
    }

    fn validate_extensions(&self) -> Result<(), &'static str> {
        // Keep the existing bounded schema and executable-suffix exclusions.
        if self.extensions.is_empty() || self.extensions.len() > 128
            || !self.extensions.iter().all(|e| paths::valid_extension(e))
        {
            return Err("configuration_invalid");
        }
        Ok(())
    }
}

pub fn encode_config(config: &Config) -> Result<Vec<u8>, &'static str> {
    // Produce readable UTF-8 JSON and verify that the host can read it back.
    let mut bytes = serde_json::to_vec_pretty(config).map_err(|_| "configuration_invalid")?;
    bytes.push(b'\n');
    parse_config(&bytes)?;
    Ok(bytes)
}

#[cfg(windows)]
pub fn validate_editor(path: &Path) -> Result<PathBuf, &'static str> {
    // Apply the same checks to both the selected path and its resolved target.
    if !platform::editor_is_allowed(path) {
        return Err("editor_invalid");
    }
    let editor = platform::canonical_file_path(path).map_err(|_| "editor_unavailable")?;
    if !platform::editor_is_allowed(&editor) {
        return Err("editor_invalid");
    }
    Ok(editor)
}

#[cfg(not(windows))]
pub fn validate_editor(_path: &Path) -> Result<PathBuf, &'static str> {
    // Do not define a weaker editor policy for an unsupported platform.
    Err("unsupported_platform")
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
    fn shared_config_round_trip() {
        // Preserve Unicode and punctuation, including case in an existing suffix list.
        let config = Config::new(PathBuf::from("editor # 日本語.exe"),
            vec!["HTML".into(), "xml".into()]).unwrap();
        let bytes = encode_config(&config).unwrap();
        assert_eq!(parse_config(&bytes).unwrap(), config);
        assert!(bytes.ends_with(b"\n"));
        assert!(Config::new(PathBuf::from("editor.exe"), vec!["EXE".into()]).is_err());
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
