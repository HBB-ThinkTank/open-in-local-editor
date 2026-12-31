# OILE — Roadmap

The project is intentionally small. Implement and test each stage before expanding the scope.

## Stage 1 — Windows native host

- Implement a Rust Native Messaging host with a minimal versioned protocol for connection checks and opening a document.
- Implement local editor selection and extension allow-list configuration independently of untrusted launch requests.
- Validate and decode file URLs, including Unicode, encoded percent signs and hash characters, fragments, drive letters and mapped drives.
- Test rejection of malformed messages, remote URLs, disallowed extensions, directories, missing files, device paths, alternate streams and unexpected arguments.
- Launch the selected editor directly. Test that spaces, quotes and other special characters cannot create additional arguments.
- Implement inspectable per-user registration and uninstallation.

## Stage 2 — Chromium extension

- Create a Manifest V3 extension with a context menu and toolbar action for eligible local documents.
- Add settings and clear connection/error feedback.
- Test manual installation, file URL access and stable extension identity in Chrome and Edge.
- Test opening original files with at least two editors and verify that no command is issued on unsupported pages.

## Stage 3 — Gecko extension

- Reuse common extension logic and introduce Firefox-specific manifest and Native Messaging registration.
- Test temporary installation and the use of a stable Gecko add-on ID.
- Evaluate Mozilla's unlisted signing process for permanent self-distribution via GitHub.
- Test Firefox independently; evaluate other Gecko browsers individually.

## Stage 4 — First release

- Complete and verify platform-specific installation, update and removal instructions.
- Publish extension packages, native host and checksums through GitHub Releases. Use `OILE vX.Y.Z` for public release titles and `vX.Y.Z` for version tags.
- Test fresh installations, upgrades and removal, including non-ASCII paths and mapped network drives.
- Review permissions, trust boundaries, dependencies and security regression tests.
- Establish a vulnerability reporting channel and document supported browsers and operating systems.

## Later possibilities

- Linux and macOS native hosts and registration.
- Editor preferences per file type.
- Optional direct UNC path support if not included in the initial release.
- Remote editing through FTP, FTPS or SFTP, only after a separate design for credentials, transport security, explicit download/upload, conflict handling and user consent.

No public browser-store listing is planned at present. Dates and version numbers are intentionally unspecified until the implementation has been tested.
