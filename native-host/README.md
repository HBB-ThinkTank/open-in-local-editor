# Native host prototype

Windows is the first target. This is an untested development prototype, not an installer or a supported release.

## Build and test

From this directory, using an installed Rust toolchain:

```powershell
cargo test
cargo build
```

The executable will be at `target\debug\open-in-local-editor-host.exe`. Retain the generated Cargo.lock for review and reproducible subsequent builds. No lockfile has been generated yet.

## Local configuration

Create the directory `%LOCALAPPDATA%\Open in Local Editor` and save a UTF-8 JSON file named `config.json` there, for example:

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

A successful launch means the OS accepted the process launch, not that the editor displayed the document. Errors use short stable codes without private file paths.

## Current limitations

- Windows browser registration, extension implementation and the configuration UI are pending.
- Direct UNC URLs are rejected. Mapped drives that resolve to UNC paths are also rejected by this prototype; mapped-drive compatibility needs Windows testing and a deliberate resolved-path policy.
- Windows canonical paths may use the verbatim path prefix. Compatibility with individual editors requires testing.
- Filesystem checks cannot eliminate races with another process modifying paths at the same time.
- The host relies on the browser's native-host registration to restrict callers. It is not a boundary against arbitrary processes running under the same user account.
- The editor may independently execute plug-ins or perform network activity.
- Unit tests are included, but neither a Rust build nor Windows runtime testing has yet been performed.

Reference: [Chromium Native Messaging](https://developer.chrome.com/docs/extensions/develop/concepts/native-messaging).
