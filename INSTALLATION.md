# OILE — Manual installation

## Status

These instructions describe the planned installation workflow. The repository contains a Windows native host prototype and development browser extensions. See [development identity checks](extensions/README.md) for the currently available browser tests. A per-user [Windows development installer](installer/windows/README.md) is available, but no release packages or supported release binaries exist yet. Package names, exact native-host configuration and supported browser versions will be documented after testing.

## Distribution

Obtain OILE release packages from this project's [GitHub Releases](https://github.com/HBB-ThinkTank/open-in-local-editor/releases) when available. Verify published SHA-256 checksums before installation. No public browser-store listing is currently planned.

## Windows native helper

Both browser families require a separately installed Native Messaging host. The [Windows development installer](installer/windows/README.md) places both executables and the unpacked browser packages in a permanent per-user directory and registers explicitly selected browsers. It supports updates, status and uninstallation while retaining the user's configuration. Its Windows runtime checks are pending.

For manual installation, the intended workflow is per user, without administrator privileges:

1. Extract the native helper and configurator into the same permanent local directory.
2. Select an installed editor in the [standalone configuration utility](configurator/README.md) and save the desired file suffixes.
3. Register the native host for the intended browser and exact installed extension ID. Chromium uses allowed origins; Firefox uses allowed extension IDs. Windows registration locations differ by browser.
4. Use the extension's connection test and the Settings… action in its toolbar popup.

The standalone configurator currently requires a development build; see its [browser launch instructions](configurator/README.md#open-settings-from-the-browser-windows-development). The development registration utility is described in the [native host documentation](native-host/README.md#development-registration-windows). Chrome registration and removal have been tested on Windows; the development installer and Edge testing are pending. No release installer is available. Moving the executable or extension may require updating its registration. Do not register unknown extension IDs or use unrestricted command launchers.

## Chromium browsers

### Chrome and Edge — unpacked installation

1. Extract the Chromium extension package to a permanent directory containing its manifest.json.
2. Open chrome://extensions in Chrome or edge://extensions in Edge.
3. Enable Developer mode.
4. Choose Load unpacked and select the directory containing manifest.json.
5. Open the extension's details and enable Allow access to file URLs if required.
6. Verify the displayed extension ID against the [documented stable identity](extensions/README.md).
7. Register the native helper for that browser and ID, then test the connection.
8. Open a supported local document and choose Open in Local Editor from the context menu or toolbar.

Keep the extension directory in place. The manifest public key fixes the unpacked extension ID independently of its directory. Verify the ID after moving or reinstalling the extension. Other Chromium browsers may use different settings pages and registration locations.

Browser or organisational policies may restrict developer-mode installation.

Official documentation: [Chrome local installation](https://developer.chrome.com/docs/extensions/get-started/tutorial/hello-world), [file URL permissions](https://developer.chrome.com/docs/extensions/develop/concepts/declare-permissions), [Edge sideloading](https://learn.microsoft.com/en-us/microsoft-edge/extensions/getting-started/extension-sideloading).

## Firefox and Gecko browsers

### Temporary unsigned installation — development and testing

1. Extract the Firefox extension package.
2. Open about:debugging#/runtime/this-firefox.
3. Choose Load Temporary Add-on.
4. Select manifest.json in the extension directory.
5. Register the native helper for the extension's declared Gecko add-on ID.
6. Test the connection and open a supported local document.

Firefox removes temporary add-ons when the browser restarts. Repeat the loading step for a new session. This is not a permanent installation method.

### Permanent installation without a public store listing

Regular Firefox release and beta builds require Mozilla-signed add-ons. A public listing is not required: Mozilla supports signing for self-distribution (unlisted add-ons).

Once a signed XPI is available on GitHub Releases:

1. Download the signed XPI and verify its published checksum.
2. Open about:addons in Firefox.
3. Open the settings gear and choose Install Add-on From File.
4. Select the XPI and confirm the installation.
5. Register the native helper for the extension's declared ID if not already registered.
6. Test the connection and open a supported local document.

A signed package is not yet available. Without Mozilla signing, temporary installation is the supported development route for ordinary Firefox builds. Other Gecko-based browsers and special Firefox editions may have different policies; they will be evaluated individually. Disabling signature enforcement is not part of the recommended installation process.

Official documentation: [temporary installation](https://developer.mozilla.org/en-US/docs/Mozilla/Add-ons/WebExtensions/Your_first_WebExtension), [signing and distribution](https://extensionworkshop.com/documentation/publish/signing-and-distribution-overview/), [installing self-distributed extensions](https://extensionworkshop.com/documentation/publish/install-self-distributed/).

## Updates and removal

For unpacked Chromium installations, replace the files in the existing extension directory with the corresponding new release and reload the extension in the extensions manager. Verify its ID and connection. For Firefox, install the new signed XPI when available. Automatic update infrastructure is not planned for the initial release.

Remove the extension through the browser's extension manager. The [Windows development setup](installer/windows/README.md#status-update-and-removal) provides an uninstall action for its permanent installation and matching registrations, retaining the personal configuration. Update and removal checks will be verified before release.

## Troubleshooting

If the helper is not detected, check the browser-specific registration, extension ID and executable location. If local documents cannot be opened, check file URL access, the allowed extensions and the editor configuration.

Do not weaken security settings to work around an installation error. Report reproducible failures through GitHub Issues, excluding private file paths and credentials.
