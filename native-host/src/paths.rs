//! Shared document extension policy.

pub const DEFAULT_EXTENSIONS: &[&str] = &[
    "html", "htm", "xhtml", "xht", "shtml", "xml", "xsl", "xslt", "xsd",
    "css", "js", "mjs", "json", "jsonld", "csv", "tsv", "svg", "txt", "md",
];

pub fn valid_extension(extension: &str) -> bool {
    // Keep configuration simple and reject wildcard or executable file types.
    !extension.is_empty()
        && extension.len() <= 16
        && extension.bytes().all(|b| b.is_ascii_alphanumeric())
        && !matches!(extension.to_ascii_lowercase().as_str(),
            "exe" | "com" | "bat" | "cmd" | "ps1" | "psm1" | "vbs" | "vbe" |
            "wsf" | "wsh" | "jse" | "hta" | "msi" | "msp" | "scr" | "lnk" |
            "url" | "pif" | "cpl" | "dll" | "sys" | "reg")
}

#[cfg(any(windows, test))]
pub mod windows;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unsafe_extension_configuration() {
        // Allow ordinary web-source extensions, not executable or wildcard types.
        assert!(DEFAULT_EXTENSIONS.iter().all(|e| valid_extension(e)));
        for e in ["", "*", ".html", "EXE", "cmd", "lnk", "ps1"] {
            assert!(!valid_extension(e));
        }
    }
}
