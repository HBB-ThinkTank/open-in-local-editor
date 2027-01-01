//! Local configuration snapshots and safe replacement.
use open_in_local_editor_host::config::{self, Config, MAX_CONFIG_BYTES};
use std::{
    fs,
    io::{self, Read, Write},
    path::Path,
};

pub struct Snapshot {
    original: Option<Vec<u8>>,
    pub config: Option<Config>,
}

fn read_bytes(path: &Path) -> Result<Option<Vec<u8>>, String> {
    // Refuse links, directories and oversized data instead of treating them as missing.
    match fs::symlink_metadata(path) {
        Ok(meta) if !meta.file_type().is_file() => {
            return Err("The configuration is not a regular file.".into());
        }
        Ok(_) => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("Cannot inspect the configuration: {e}")),
    }
    let file = fs::File::open(path).map_err(|e| format!("Cannot read the configuration: {e}"))?;
    let mut bytes = Vec::new();
    file.take((MAX_CONFIG_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("Cannot read the configuration: {e}"))?;
    if bytes.len() > MAX_CONFIG_BYTES {
        return Err("The configuration exceeds 64 KiB.".into());
    }
    Ok(Some(bytes))
}

pub fn load(path: &Path) -> Result<Snapshot, String> {
    // Keep the original bytes for conflict detection; never silently replace invalid JSON.
    if !path.is_absolute() {
        return Err("The configuration location is not an absolute path.".into());
    }
    let original = read_bytes(path)?;
    let config = original
        .as_deref()
        .map(config::parse_config)
        .transpose()
        .map_err(|_| "The existing configuration is invalid. Correct it manually and reload.")?;
    Ok(Snapshot { original, config })
}

pub fn save(path: &Path, snapshot: &Snapshot, config: &Config) -> Result<(), String> {
    // Validate the serialised configuration before touching the destination.
    let bytes = config::encode_config(config)
        .map_err(|_| "The configuration is invalid or too large.")?;
    let parent = path.parent().ok_or("Invalid configuration directory.")?;

    // Detect ordinary changes since the dialog opened, and avoid rewriting unchanged settings.
    if read_bytes(path)? != snapshot.original {
        return Err("The configuration has changed outside this window. Cancel and reopen it.".into());
    }
    if snapshot.config.as_ref() == Some(config) {
        return Ok(());
    }

    // Write to a temporary file in the same directory, so replacement stays on one filesystem.
    fs::create_dir_all(parent).map_err(|e| format!("Cannot create the configuration directory: {e}"))?;
    let mut temporary = tempfile::NamedTempFile::new_in(parent)
        .map_err(|e| format!("Cannot create a temporary configuration: {e}"))?;
    temporary.write_all(&bytes).map_err(|e| format!("Cannot write the configuration: {e}"))?;
    temporary.as_file().sync_all().map_err(|e| format!("Cannot flush the configuration: {e}"))?;

    // Check once more before replacement. The no-clobber case also protects a newly created file.
    if read_bytes(path)? != snapshot.original {
        return Err("The configuration has changed outside this window. Cancel and reopen it.".into());
    }
    let result = if snapshot.original.is_some() {
        temporary.persist(path)
    } else {
        temporary.persist_noclobber(path)
    };
    result.map_err(|e| format!("Cannot save the configuration: {}", e.error))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn sample(extension: &str) -> Config {
        // Storage tests exercise the schema without depending on an installed editor.
        Config::new(PathBuf::from("editor # 日本語.exe"), vec![extension.into()]).unwrap()
    }

    #[test]
    fn read_and_save_without_touching_other_files() {
        // Loading or cancelling a new configuration must not create files or directories.
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("settings").join("config.json");
        let initial = load(&path).unwrap();
        assert!(!path.parent().unwrap().exists());
        assert!(initial.config.is_none());

        // Creating and replacing the file must preserve the shared format and other local files.
        save(&path, &initial, &sample("html")).unwrap();
        let other = path.with_file_name("other.txt");
        fs::write(&other, "keep").unwrap();
        let loaded = load(&path).unwrap();
        assert_eq!(loaded.config.as_ref(), Some(&sample("html")));
        save(&path, &loaded, &sample("xml")).unwrap();
        assert_eq!(load(&path).unwrap().config, Some(sample("xml")));
        assert_eq!(fs::read_to_string(other).unwrap(), "keep");
    }

    #[test]
    fn refuses_external_changes_and_invalid_data() {
        // A second writer must not be silently overwritten, including first-time creation.
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("config.json");
        let missing = load(&path).unwrap();
        let original = config::encode_config(&sample("html")).unwrap();
        fs::write(&path, &original).unwrap();
        assert!(save(&path, &missing, &sample("xml")).is_err());
        assert_eq!(fs::read(&path).unwrap(), original);
        let loaded = load(&path).unwrap();
        fs::write(&path, b"not JSON").unwrap();
        assert!(save(&path, &loaded, &sample("xml")).is_err());
        assert!(load(&path).is_err());
        assert_eq!(fs::read(&path).unwrap(), b"not JSON");

        // Oversized input and directories are also rejected without replacement.
        fs::write(&path, vec![b' '; MAX_CONFIG_BYTES + 1]).unwrap();
        assert!(load(&path).is_err());
        fs::remove_file(&path).unwrap();
        fs::create_dir(&path).unwrap();
        assert!(load(&path).is_err());
    }

    #[test]
    fn unchanged_settings_keep_original_bytes() {
        // Saving an unmodified legacy file preserves its formatting and omitted defaults.
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("config.json");
        let original = br#"{ "editor": "editor.exe" }"#;
        fs::write(&path, original).unwrap();
        let loaded = load(&path).unwrap();
        save(&path, &loaded, loaded.config.as_ref().unwrap()).unwrap();
        assert_eq!(fs::read(&path).unwrap(), original);
    }
}
