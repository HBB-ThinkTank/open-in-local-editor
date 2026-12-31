# Browser extension foundations

Both manifests use Manifest V3 and version 0.1.0. They are identity-only development foundations: no scripts, toolbar actions, context menus, host permissions or Native Messaging permissions are enabled yet.

## Stable identities

| Browser family | Extension ID |
| --- | --- |
| Chromium | `mdgcgdopdeekbdinnbpjpchjhgebgjhl` |
| Gecko | `open-in-local-editor@hbb-thinktank` |

The Chromium ID is derived from the first 128 bits of the SHA-256 digest of the DER-encoded RSA public key in `chromium/manifest.json`, with hexadecimal digits mapped to the letters a–p. Preserve the public key in future unpacked versions. The matching private key was deliberately not retained: this identity is intended for unpacked distribution, not signed CRX packages. A future signed CRX distribution would require a separately planned identity and registration migration.

The Gecko ID is explicitly declared in `gecko/manifest.json`. Preserve it for future versions and Mozilla unlisted signing. Firefox signing is not yet performed. The manifest declares no data collection.

## Development identity checks

- Chrome: open `chrome://extensions`, enable Developer mode and load `extensions/chromium` unpacked. Compare the displayed ID with the table.
- Edge: repeat using `edge://extensions` and the same directory.
- Firefox: open `about:debugging#/runtime/this-firefox`, load `extensions/gecko/manifest.json` as a temporary add-on, and compare the Extension ID (not the internal UUID).

No native host registration or file access is needed for these checks. Remove the temporary development extensions if no longer needed.

## Native Messaging contract

The intended host name is `com.hbb.open_in_local_editor`. Chromium registration must allow only `chrome-extension://mdgcgdopdeekbdinnbpjpchjhgebgjhl/`; Gecko registration must allow only `open-in-local-editor@hbb-thinktank`.

Future shared extension logic will send only the version 1 requests defined in [the native host documentation](../native-host/README.md). Browser-specific entry points and packaging will be introduced when that logic is implemented. No browser-originated request can change the editor configuration.

A stable unpacked ID is not a cryptographic proof of publisher identity. Native host validation remains essential.

References: [Chromium manifest key](https://developer.chrome.com/docs/extensions/reference/manifest/key), [Gecko browser-specific settings](https://developer.mozilla.org/en-US/docs/Mozilla/Add-ons/WebExtensions/manifest.json/browser_specific_settings).
