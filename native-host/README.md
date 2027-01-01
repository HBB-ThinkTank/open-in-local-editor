# OILE — Native host prototype

Windows is the first target. The original host passed six unit tests and manual Windows tests for local files, Unicode, rejected requests and one mapped network drive. The refactored host subsequently passed ten unit tests and a mapped-drive editor launch. The registration additions passed thirteen unit tests, and Chrome registration and initial end-to-end browser checks succeeded. This remains a development prototype, not a supported release.

## Build and test

From this directory, using an installed Rust toolchain:

```powershell
cargo test --locked
cargo build --locked
```

The executable will be at `target\debug\open-in-local-editor-host.exe`. Cargo.lock is tracked to retain resolved dependency versions.

## Module organisation

- `main.rs` and `protocol.rs`: entry point and platform-independent framing.
- `lib.rs`: shared configuration and platform policy exposed to the standalone configurator.
- `config.rs`: shared configuration schema, loading and extension checks.
- `launcher.rs`: shared validation sequence and direct process launch.
- `paths.rs`: common extension policy.
- `paths/windows.rs`: Windows URL decoding and component validation, testable independently of Windows.
- `platform/mod.rs` and `platform/windows.rs`: platform boundary, configuration location and canonical filesystem checks.

Future Linux and macOS adapters will implement the same five operations: configuration location, URL-to-path conversion, canonical file validation, editor-facing path conversion and editor validation. Native Messaging registration and local administrative CLI commands will be separate from the browser request protocol. The settings operation launches only the fixed local configurator executable; it does not expose configuration data or editing through Native Messaging.

## Development registration (Windows)

For permanent per-user installation, use the [Windows development installer](../installer/windows/README.md). The commands below continue to support registering a development executable in place. Unregister that executable before migrating its browser registrations.

The new Windows-only dependency is winreg 0.56.0. On the first build after adding it, run `cargo test` (without `--locked`) to resolve and review the updated Cargo.lock; then resume locked builds.

From this directory after building, use:

```powershell
.\target\debug\open-in-local-editor-host.exe --install chrome
.\target\debug\open-in-local-editor-host.exe --status chrome
.\target\debug\open-in-local-editor-host.exe --uninstall chrome
```

Replace chrome with edge or firefox to manage that browser separately. The executable is registered in place; no files are copied. For development, keep the executable at its build location until unregistered. Uninstall before moving or replacing the installation directory. Registration creates a browser-specific manifest under the existing per-user configuration directory, in NativeMessagingHosts/<browser>/, and one corresponding HKCU host key. It refuses conflicting manifests and registry values. Removal retains the executable, configuration and parent directories. The operations are not transactional; after an interrupted or failed write, inspect the files and registry before retrying. Status checks the current user's expected entries only; it does not prove browser connectivity or detect policy restrictions or machine-wide fallback registrations.

The browser extensions include Native Messaging permission and explicit actions. Registration alone does not establish a working browser connection; see the extension functional checks. The [standalone configurator](../configurator/README.md) is a separate executable. Place it next to the registered native host to make the Settings… button available; the browser can request only that fixed executable, with no supplied arguments.

## Local configuration

Use the [standalone configurator](../configurator/README.md) to create or edit the settings. Alternatively, create the directory `%LOCALAPPDATA%\Open in Local Editor` and save a UTF-8 JSON file named `config.json` there, for example:

```json
{
  "editor": "C:\\Program Files\\Notepad++\\notepad++.exe"
}
```

An optional `extensions` array replaces the default list, using suffixes without dots, for example `["html", "htm", "xml", "css"]`.

Only choose a trusted installed editor executable. The host cannot prove that an arbitrary executable is an editor; its launcher deny-list is defence in depth, not a security sandbox. No editor configuration is accepted from browser messages.

## Protocol version 1

Each message uses a native-endian unsigned 32-bit byte length followed by UTF-8 JSON, with a 64 KiB input limit. Standard output is reserved for framed responses.

Connection check:

```json
{"version":1,"operation":{"type":"ping"}}
```

Open a document:

```json
{"version":1,"operation":{"type":"open","url":"file:///C:/Documents/example.html"}}
```

Example response:

```json
{"version":1,"ok":true,"code":"launched"}
```

Open the local configurator (no parameters):

```json
{"version":1,"operation":{"type":"configure"}}
```

The host resolves only `open-in-local-editor-configurator.exe` next to its running executable on Windows. The success code is `configurator_launched`; missing or rejected files return `configurator_unavailable`, and launch failures return `configurator_launch_failed`. No browser-supplied executable, URL, arguments or settings are accepted. This additive protocol version 1 operation requires an updated native host.

A successful launch means the OS accepted the process launch, not that the editor displayed the document. Errors use short stable codes without private file paths.

## Current limitations

- Chrome registration, repeated registration, removal and re-registration have been tested on Windows. Initial end-to-end Chrome communication has been verified. Edge, Firefox and registration conflict cases still require testing. The standalone configuration UI has been built and manually tested for saving and changing the editor on Windows. Browser-initiated configuration launch and changing settings have been verified in Chrome.
- Direct UNC URLs are rejected. Mapped drives that resolve to UNC paths are also rejected by this prototype; one mapped drive has been tested successfully, but other mappings need testing and a deliberate resolved-path policy.
- Windows document arguments use ordinary drive paths after canonical validation and a second resolution check. Paths that cannot be represented safely are rejected; very long paths and individual editor compatibility require testing.
- Filesystem checks cannot eliminate races with another process modifying paths at the same time.
- The host relies on the browser's native-host registration to restrict callers. It is not a boundary against arbitrary processes running under the same user account.
- The editor may independently execute plug-ins or perform network activity.
- Linux and macOS adapters and their browser registration are not implemented. Unsupported platforms continue to reject requests.

Reference: [Chromium Native Messaging](https://developer.chrome.com/docs/extensions/develop/concepts/native-messaging).
