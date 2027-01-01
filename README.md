# OILE — Open in Local Editor

<img src="assets/oile-logo.svg" alt="OILE — Open in Local Editor" width="240">

OILE (Open in Local Editor) is a lightweight browser extension for Chromium and Firefox that opens local web documents directly in a user-selected editor through a security-focused native helper.

## Project status

Development prototype. The Windows native host has passed thirteen unit tests, manual editor-launch tests and Chrome registration/removal checks. Chromium and Gecko development extensions now include browser actions and a connection test; the initial end-to-end Chrome checks on Windows have passed. Edge and Gecko runtime testing is pending. No installable release is available yet. The features below include implemented and planned capabilities.

## Purpose

Bring the desktop “Open with…” workflow to locally displayed browser documents. Use the browser for rendering and navigation, and an existing editor for editing the original source file.

## Features and planned capabilities

- Open the current local document through a browser context menu or toolbar action.
- Choose an installed editor independently of the browser using the standalone local configurator.
- Open the original file, never a DOM export or temporary copy.
- Support Unicode paths, spaces, percent-encoded characters and mapped network drives.
- Configure permitted document extensions.
- Share extension logic between Chromium and Gecko, with browser-specific manifests.
- Distribute packages through GitHub Releases without requiring a public browser-store listing.

### Proposed default file types

| Category | Extensions |
| --- | --- |
| HTML | .html, .htm, .xhtml, .xht, .shtml |
| XML | .xml, .xsl, .xslt, .xsd |
| Stylesheets | .css |
| JavaScript | .js, .mjs |
| Structured data | .json, .jsonld, .csv, .tsv |
| Vector graphics | .svg |
| Plain text | .txt, .md |

Matching is case-insensitive and uses complete suffixes, not broad wildcard expressions. Actual rendering support depends on the browser. Server-side formats such as PHP are not enabled by default.

## Architecture

A WebExtension sends a narrowly scoped request via Native Messaging to a Rust helper. The helper validates the URL and file, checks local configuration, and launches the chosen editor directly with the original file as an argument.

Windows is the first implementation target. Linux and macOS are intended subsequent targets; compatibility is not yet established.

Remote URLs, FTP/FTPS/SFTP, arbitrary commands and automatic file modification are outside the initial scope.

## Documentation

- [Browser extension foundations](extensions/README.md) — stable identities and development checks.

- [Configurator](configurator/README.md) — local editor selection and permitted suffixes; Windows development testing is pending.
- [Installation](INSTALLATION.md) — manual installation and distribution workflow; [Windows development installer](installer/windows/README.md).
- [Security](SECURITY.md) — security requirements and vulnerability reporting.
- [Roadmap](ROADMAP.md) — implementation stages and acceptance criteria.
- GitHub social preview artwork: [SVG master](assets/oile-social-preview.svg) and [1280 × 640 PNG](assets/oile-social-preview.png).

## Licence

MIT. See [LICENSE](LICENSE).
