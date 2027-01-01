# OILE — Windows development installer

A per-user PowerShell setup for installing, updating, inspecting and uninstalling the two native executables and unpacked browser extensions. It requires no elevation, network access, new Rust dependencies or changes to browser policy.

This is the development installer. It consumes the built files in the repository; a graphical or packaged release installer and signed Firefox distribution are not included yet.

## Build and install

Use PowerShell from the repository root. Build both executables:

```powershell
cargo build --locked --manifest-path native-host/Cargo.toml
cargo build --locked --manifest-path configurator/Cargo.toml
```

Close the configurator and avoid issuing extension requests while installing or updating. If a browser is still registered to the development executable, unregister it with the original executable before migrating. For example, for the existing debug Chrome registration:

```powershell
.\native-host\target\debug\open-in-local-editor-host.exe --status chrome
.\native-host\target\debug\open-in-local-editor-host.exe --uninstall chrome
```

Only unregister the development browsers that are being migrated. This does not remove their configuration or browser extension.

Install the debug builds and explicitly register Chrome and Edge:

```powershell
.\installer\windows\Setup-Oile.ps1 -Action Install -Browser chrome,edge -BuildProfile Debug
```

For release builds, build both packages with `--release` and use `-BuildProfile Release` (the default). Firefox registration is also supported through `-Browser firefox`, but Firefox runtime and permanent signed add-on installation remain untested.

The installer copies the following files into the permanent per-user directory:

```text
%LOCALAPPDATA%\Open in Local Editor\installation\
    .oile-installation.txt
    bin\
        open-in-local-editor-host.exe
        open-in-local-editor-configurator.exe
    extensions\
        chromium\
        gecko\
```

The existing `config.json` and `NativeMessagingHosts` directories remain in the parent directory. Only the native-host registration CLI writes or removes the selected browser's registration.

## Load the browser extension

Open `chrome://extensions` and `edge://extensions`. Remove any unpacked development copy that points to the repository (the stable identity is unchanged). Enable Developer mode, select **Load unpacked** and select the permanent directory:

```text
%LOCALAPPDATA%\Open in Local Editor\installation\extensions\chromium
```

Enable **Allow access to file URLs**, pin the extension if desired, verify its documented identity, and test **Test connection**, **Settings…** and **Open current document** in both browsers. The setup does not edit browser profiles, force-install extensions or weaken developer-mode or signing requirements.

## Status, update and removal

Inspect all supported per-user registrations:

```powershell
.\installer\windows\Setup-Oile.ps1 -Action Status
```

Rebuild the executables and run the same install command to update. Existing matching registrations remain in place; only missing explicitly requested registrations are added. Previously registered browsers not selected for an update retain their entries. Reload the extensions after updating.

To uninstall, close the configurator and avoid native-host requests. Remove the browser extensions manually through their extension managers, then run:

```powershell
.\installer\windows\Setup-Oile.ps1 -Action Uninstall
```

Uninstall removes the entire permanent application and its matching per-user registrations for Chrome, Edge and Firefox. It retains `config.json` and the parent directory. If no permanent installation is present, it does not touch development registrations. It refuses conflicting registrations rather than guessing ownership.

## Safety and recovery

- The application directory contains an inventory of relative paths and SHA-256 file hashes. An unrecognised, modified or augmented installation is not automatically overwritten or deleted. The inventory is an ownership and accidental-change check, not a publisher signature.
- Updates stage a complete new payload and retain the previous installation until the selected registrations are verified. An ordinary install failure attempts to remove newly created registrations and restore the old directory.
- The script deliberately refuses incomplete or conflicting registrations. Use the original owning native host to inspect, repair or unregister them; do not delete registry entries indiscriminately.
- On interruption, locked files, rollback failure or an unexpected external change, staging or backup directories may remain. Inspect the reported paths and registration status before retrying. Do not remove an executable that a registration still references. The sequence is not a fully transactional installer.
- Browser profile files, the user configuration and unrelated files are not installation payloads. The script does not use administrator privileges or change execution policy; use an environment where running trusted local scripts is permitted.

## Development validation

1. Install for Chrome and Edge after unregistering the Chrome development host.
2. Run Status; both selected registrations should report matching registry and manifest entries.
3. Load the permanent Chromium extension in both browsers and test Settings…, Test connection, local document opening and rejection of an HTTPS document.
4. Save a configuration change from Settings… and verify it takes effect in both browsers; restore the desired editor afterwards.
5. Run the same setup command again and confirm that the configuration and matching registrations are retained.
6. Remove the browser extensions and uninstall. Verify that the application directory and matching registrations are gone and that the original configuration remains.
7. Reinstall and load the permanent extension again.

Windows runtime testing of this setup is pending.
