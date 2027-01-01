# OILE — Configurator

A standalone desktop application for choosing a trusted local editor and managing permitted document suffixes. It uses the native host's shared configuration schema and editor checks. The browser does not receive additional permissions and cannot change the local settings.

## Development build (Windows)

From this directory, using the installed Rust toolchain:

```powershell
cargo test
cargo build
.\target\debug\open-in-local-editor-configurator.exe
```

The first build resolves the GUI dependencies and generates this package's Cargo.lock. Review and commit that lockfile, then use `cargo test --locked` and `cargo build --locked` for subsequent builds. The native host's lockfile and dependency set remain separate and unchanged.

The GUI uses eframe (egui) and rfd for native file selection. The portable UI is deliberately separate from platform policy: Windows is the first supported configuration target. Linux and macOS configuration locations and editor checks will be implemented alongside their native-host adapters; saving is currently disabled on unsupported platforms.

## Open settings from the browser (Windows development)

The [Windows development installer](../installer/windows/README.md) automatically places both executables together in the permanent installation. The manual steps below are for in-place development registration only.

Build both executables, then copy the configurator into the registered native host's directory. From the repository root, for a debug host registered in place:

```powershell
cargo build --locked --manifest-path native-host/Cargo.toml
cargo build --locked --manifest-path configurator/Cargo.toml
Copy-Item .\configurator\target\debug\open-in-local-editor-configurator.exe .\native-host\target\debug\
```

Reload the browser extension and choose **Settings…** in its toolbar popup. This works independently of the current page. If the registered host is elsewhere (for example a release build), copy the matching configurator next to that executable instead. Repeat the copy after rebuilding the configurator. The native host never searches for the configurator in other locations.

## Using the configurator

1. Open the application. It reads the existing per-user `config.json`, or shows the default suffixes if the file is absent.
2. Enter an absolute executable path or select the installed editor through **Browse…**. On Windows, select an EXE, not a shortcut or command interpreter.
3. Add a suffix (with or without the leading dot), select and remove a suffix, or choose **Restore defaults**. Matching is case-insensitive, duplicates cannot be added, and at least one suffix is required.
4. Choose **Save** to validate and write the settings, or **Cancel** to discard changes. Closing the window also discards unsaved changes. An unchanged configuration is not rewritten.

The Windows configuration location is `%LOCALAPPDATA%\Open in Local Editor\config.json`. The native host reloads its configuration for each open request; browser registration and a browser restart are not necessary for editing existing settings.

Existing malformed, oversized or non-regular configuration files are not overwritten. Correct the file manually and select **Reload**. The configurator detects ordinary changes since opening the window and refuses to overwrite a changed file. Cancel and reopen it if another process has edited the configuration. Files are written to a temporary file in the same directory and then replaced; filesystem and concurrent-writer races cannot be eliminated entirely.

The configuration utility never launches the selected editor, registers the host, or changes browser permissions. Only select executables you trust.

## Development checks

- Run the native host's existing tests with `cargo test --locked` from `native-host/`.
- Run the configurator's tests with `cargo test` from this directory; they cover suffix entry, initial creation, updates, unchanged files and conflicting or invalid input.
- Open a pre-existing configuration containing only an editor path. Check that the default extensions appear and that cancelling leaves the file byte-for-byte unchanged.
- Choose another trusted installed editor, change the suffix list, save, reopen and verify the settings.
- Verify that a missing or rejected executable, an executable suffix and a duplicate suffix cannot be saved or added.
- Verify that opening a permitted local document in Chrome uses the new configuration and that a removed suffix is rejected.
- Restore the previous settings or defaults as needed.

The Windows graphical build and manual editor selection and saving have succeeded. Browser-initiated launch and saving through Settings… have also been manually verified in Chrome. The remaining integration checks are pending. This is a development prototype, not an installer or a release package.
