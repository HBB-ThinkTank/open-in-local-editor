# OILE — Browser extensions

Both manifests use Manifest V3 and version 0.1.0. They provide a context menu, toolbar popup, local configurator launch and explicit connection test. Initial Chrome integration checks on Windows have passed. Other browsers still require runtime testing.

The public project name is OILE; the browser extension remains named Open in Local Editor. Its technical identifiers remain unchanged.

## Stable identities

| Browser family | Extension ID |
| --- | --- |
| Chromium | `mdgcgdopdeekbdinnbpjpchjhgebgjhl` |
| Gecko | `open-in-local-editor@hbb-thinktank` |

The Chromium ID is derived from the first 128 bits of the SHA-256 digest of the DER-encoded RSA public key in `chromium/manifest.json`, with hexadecimal digits mapped to the letters a–p. Preserve the public key in future unpacked versions. The matching private key was deliberately not retained: this identity is intended for unpacked distribution, not signed CRX packages. A future signed CRX distribution would require a separately planned identity and registration migration.

The Gecko ID is explicitly declared in `gecko/manifest.json`. Preserve it for future versions and Mozilla unlisted signing. Firefox signing is not yet performed. The manifest declares no data collection.

## Development identity checks

The [Windows development installer](../installer/windows/README.md) copies the browser packages to a permanent per-user directory; the same identity checks apply to those copies. No extension is force-installed by setup.

- Chrome: open `chrome://extensions`, enable Developer mode and load `extensions/chromium` unpacked. Compare the displayed ID with the table.
- Edge: repeat using `edge://extensions` and the same directory.
- Firefox: open `about:debugging#/runtime/this-firefox`, load `extensions/gecko/manifest.json` as a temporary add-on, and compare the Extension ID (not the internal UUID).

No native host registration or file access is needed for identity checks. For functional testing, register the host for the selected browser and enable file URL access in Chromium. Reload the extension after updating its files.

## Native Messaging contract

The intended host name is `com.hbb.open_in_local_editor`. Chromium registration must allow only `chrome-extension://mdgcgdopdeekbdinnbpjpchjhgebgjhl/`; Gecko registration must allow only `open-in-local-editor@hbb-thinktank`.

Shared extension logic sends only the version 1 requests defined in [the native host documentation](../native-host/README.md). Chromium uses a service worker; Gecko uses background scripts. No browser-originated request can change the editor configuration. The Settings… action sends a parameterless configure request; the native host launches only its fixed sibling configurator.

A stable unpacked ID is not a cryptographic proof of publisher identity. Native host validation remains essential.

References: [Chromium manifest key](https://developer.chrome.com/docs/extensions/reference/manifest/key), [Gecko browser-specific settings](https://developer.mozilla.org/en-US/docs/Mozilla/Add-ons/WebExtensions/manifest.json/browser_specific_settings).

## Shared source and development packages

The canonical shared source is in `shared/`. Both loadable browser directories contain identical copies so that no build tool, symlink or additional runtime is required. After editing shared files, synchronise both copies before committing. A packaging or synchronisation check should be added before release.

## Artwork

The full project logo is [oile-logo.svg](../assets/oile-logo.svg). The square browser artwork, including the OILE wordmark at every size, is maintained in [shared/icons/oile-browser.svg](shared/icons/oile-browser.svg). Each PNG is rendered directly from this SVG with a transparent background. Keep the two loadable browser directories in sync with `shared/icons/`. The manifests select the appropriate PNG sizes for the extension and toolbar.

## Functional checks

1. Register the native host for the chosen browser using the native host CLI.
2. Reload the extension and enable Allow access to file URLs in Chromium.
3. Pin the extension and open its toolbar popup. Select Test connection; expect Native host connection successful.
4. Open an existing local HTML file, select Open current document and verify the original file opens in the configured editor.
5. Right-click a local document and choose Open in Local Editor. A badge and toolbar tooltip report the outcome.
6. On an HTTPS page, verify that the context menu is absent and the popup refuses to open the page. The connection test remains available.
7. Test a disallowed local file type and verify that the native host refuses it.
8. With the configurator next to the registered native host, select Settings… from the toolbar on both a local and an HTTPS page. Verify that only the local configuration window opens and that changes require an explicit Save within that window. Close it and temporarily move the configurator away; verify the missing-configurator error, then restore it.

The file-only host permission permits reading local tab URLs. No content scripts, remote host permissions, document-content access or external message handlers are used. The native host remains authoritative for file extension and path checks. The context menu opens the top-level document, even when invoked over a link or image. The popup requires an explicit button press; opening the popup alone does not start the native host.

Firefox and Edge have not yet been runtime-tested. No signed Firefox package is available.
