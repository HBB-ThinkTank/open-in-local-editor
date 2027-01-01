# OILE — Security

## Status

This document specifies design requirements. No implementation has yet been audited or released.

## Trust boundaries

The browser extension, Native Messaging host, local configuration and chosen editor are separate trust boundaries. A local file may contain hostile content. Its contents must never supply an executable path or an executable command.

The native host runs with the signed-in user's existing operating-system privileges; it is not a sandbox and does not provide a privilege boundary against other processes running as that user.

## Required safeguards

- Only an explicit user action in the extension may initiate opening a document.
- Do not inject scripts into pages or expose a page-to-native messaging bridge.
- Register only the intended extension identifiers with the native host. A stable unpacked Chromium ID is not a publisher authentication mechanism; never rely on it instead of native host validation.
- Accept a small, versioned message schema, with bounded message sizes and strict validation. Reject unknown operations and unexpected fields.
- Accept only file URLs in the initial release. Reject remote schemes, credentials, malformed encoding, embedded NULs, ambiguous paths, device namespaces and alternate data streams.
- Decode URL paths exactly once, distinguish URL fragments from encoded filename characters, and validate the resulting absolute path.
- Require an existing regular file with an explicitly permitted, case-insensitive extension. Validate the resolved target as well as the supplied path; account for symbolic links and Windows reparse points.
- Reject directories and executable or script-launcher targets as editor choices. Editor configuration must be a deliberate local user action; no browser message may supply an executable path or arbitrary arguments for a launch.
- An explicit Settings… action may request only the fixed configurator executable next to the running native host, without parameters. Reject other names, redirected resolved targets and non-regular files; never search PATH. The browser may not read or write settings through Native Messaging.
- Launch the configured editor directly, without a shell or command-string interpolation. Pass the document as a single path argument. Do not support arbitrary argument templates in the first release.
- Support mapped network drives subject to the user's access. Direct UNC paths are a proposed opt-in; explicitly distinguish network access from physical local storage and test both cases.
- Request only browser permissions necessary for the workflow; avoid broad website access.
- Do not install a background service, request elevation, change certificate stores, weaken security policies, download dependencies at runtime or transmit telemetry.
- Do not read, upload or modify document contents in the native host. The chosen editor may independently have its own capabilities and network behaviour.

## Installation and supply chain

Provide inspectable per-user registration and removal procedures. Keep the executable and registration manifests in predictable user-controlled locations. Publish hashes for release assets and document how to verify them. Prefer pinned dependencies and review changes to dependencies and build processes.

Do not ask users to disable antivirus protection or browser signature enforcement. Investigate suspected false positives before recommending installation.

## Reporting vulnerabilities

Use GitHub's private vulnerability reporting facility if it is enabled. Otherwise, open an issue requesting a private reporting channel without including exploit details, private paths or other sensitive information. A dedicated reporting channel and supported-version policy will be established before the first stable release.
