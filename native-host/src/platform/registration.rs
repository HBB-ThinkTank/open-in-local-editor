//! Per-user Windows Native Messaging registration.

use crate::registration::{self, Browser, HOST_NAME};
use std::{env, fs, io::{self, Read, Write}, path::{Path, PathBuf}};
use winreg::{RegKey, enums::{HKEY_CURRENT_USER, KEY_READ, REG_CREATED_NEW_KEY, REG_OPENED_EXISTING_KEY, REG_SZ}};

fn registry_path(browser: Browser) -> String {
    // Use only documented browser-specific per-user locations.
    let parent = match browser {
        Browser::Chrome => r"Software\Google\Chrome\NativeMessagingHosts",
        Browser::Edge => r"Software\Microsoft\Edge\NativeMessagingHosts",
        Browser::Firefox => r"Software\Mozilla\NativeMessagingHosts",
    };
    format!(r"{parent}\{HOST_NAME}")
}

fn manifest_path(browser: Browser) -> io::Result<PathBuf> {
    // Give each browser its own manifest, leaving configuration untouched.
    let base = super::config_path().map_err(io::Error::other)?;
    let parent = base.parent().ok_or_else(|| io::Error::other("Invalid configuration directory"))?;
    Ok(parent.join("NativeMessagingHosts").join(browser.name()).join(format!("{HOST_NAME}.json")))
}

fn expected_manifest(browser: Browser) -> io::Result<Vec<u8>> {
    // Register the current executable in place, using ordinary Windows syntax.
    let executable = env::current_exe()?;
    let executable = super::windows::registration_executable_path(&executable).map_err(io::Error::other)?;
    let value = registration::manifest(browser, &executable).map_err(io::Error::other)?;
    let mut bytes = serde_json::to_vec_pretty(&value).map_err(io::Error::other)?;
    bytes.push(b'\n');
    Ok(bytes)
}

fn existing_manifest(path: &Path) -> io::Result<Option<Vec<u8>>> {
    // Read bounded data and refuse links or non-regular manifest files.
    match fs::symlink_metadata(path) {
        Ok(meta) if !meta.file_type().is_file() => return Err(io::Error::other("Manifest is not a regular file")),
        Ok(_) => {},
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    }
    let mut bytes = Vec::new();
    fs::File::open(path)?.take(65_537).read_to_end(&mut bytes)?;
    if bytes.len() > 65_536 {
        return Err(io::Error::other("Manifest is too large"));
    }
    Ok(Some(bytes))
}

fn owns_key(key: &RegKey, path: &Path) -> io::Result<bool> {
    // Only accept a key containing exactly our expected default string value.
    if key.enum_keys().next().is_some() {
        return Ok(false);
    }
    let mut values = key.enum_values();
    let Some(value) = values.next() else { return Ok(false); };
    let (name, raw) = value?;
    if !name.is_empty() || raw.vtype != REG_SZ || values.next().is_some() {
        return Ok(false);
    }
    let actual: String = key.get_value("")?;
    Ok(Path::new(&actual) == path)
}

fn open_key(root: &RegKey, key: &str) -> io::Result<Option<RegKey>> {
    // Distinguish an absent key from access failures.
    match root.open_subkey_with_flags(key, KEY_READ) {
        Ok(key) => Ok(Some(key)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

pub fn install(browser: Browser) -> io::Result<()> {
    // Refuse to overwrite any existing registration or manifest that differs.
    let root = RegKey::predef(HKEY_CURRENT_USER);
    let key_path = registry_path(browser);
    let path = manifest_path(browser)?;
    let path_string = path.to_str().filter(|_| path.is_absolute())
        .ok_or_else(|| io::Error::other("Invalid manifest path"))?;
    let expected = expected_manifest(browser)?;
    if let Some(key) = open_key(&root, &key_path)? {
        if !owns_key(&key, &path)? {
            return Err(io::Error::other("Conflicting registry entry; no changes made"));
        }
    }
    match existing_manifest(&path)? {
        Some(bytes) if bytes != expected => return Err(io::Error::other("Conflicting manifest; no changes made")),
        Some(_) => {},
        None => {
            // Create only our own manifest; never truncate an existing file.
            fs::create_dir_all(path.parent().ok_or_else(|| io::Error::other("Invalid manifest directory"))?)?;
            let mut file = fs::OpenOptions::new().write(true).create_new(true).open(&path)?;
            file.write_all(&expected)?;
            file.sync_all()?;
        }
    }

    // Write only the default REG_SZ value of this project's host key.
    let (key, disposition) = root.create_subkey(&key_path)?;
    match disposition {
        REG_CREATED_NEW_KEY => key.set_value("", &path_string)?,
        REG_OPENED_EXISTING_KEY => {
            if !owns_key(&key, &path)? {
                return Err(io::Error::other("Conflicting registry entry"));
            }
        }
    }
    println!("Registered {}: {}", browser.name(), path.display());
    Ok(())
}

pub fn uninstall(browser: Browser) -> io::Result<()> {
    // Remove only matching registration data; retain the executable and user settings.
    let root = RegKey::predef(HKEY_CURRENT_USER);
    let key_path = registry_path(browser);
    let path = manifest_path(browser)?;
    let existing = existing_manifest(&path)?;
    if let Some(bytes) = &existing {
        if *bytes != expected_manifest(browser)? {
            return Err(io::Error::other("Conflicting manifest; no changes made"));
        }
    }
    if let Some(key) = open_key(&root, &key_path)? {
        if !owns_key(&key, &path)? {
            return Err(io::Error::other("Conflicting registry entry; no changes made"));
        }
        drop(key);
        // Non-recursive deletion cannot remove a tree of unrelated keys.
        root.delete_subkey(&key_path)?;
    }
    if existing.is_some() {
        fs::remove_file(&path)?;
    }
    println!("Unregistered {}", browser.name());
    Ok(())
}

pub fn status(browser: Browser) -> io::Result<()> {
    // Inspect the exact registration and manifest without changing either.
    let root = RegKey::predef(HKEY_CURRENT_USER);
    let path = manifest_path(browser)?;
    let registry = match open_key(&root, &registry_path(browser))? {
        Some(key) if owns_key(&key, &path)? => "matching",
        Some(_) => "conflicting",
        None => "missing",
    };
    let manifest = match existing_manifest(&path)? {
        Some(bytes) if bytes == expected_manifest(browser)? => "matching",
        Some(_) => "conflicting",
        None => "missing",
    };
    println!("{}: registry={}, manifest={}", browser.name(), registry, manifest);
    println!("Manifest: {}", path.display());
    Ok(())
}
