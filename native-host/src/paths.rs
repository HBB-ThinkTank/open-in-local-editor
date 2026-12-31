//! Strict Windows file URL and document extension validation.

pub const DEFAULT_EXTENSIONS: &[&str] = &[
    "html", "htm", "xhtml", "xht", "shtml", "xml", "xsl", "xslt", "xsd",
    "css", "js", "mjs", "json", "jsonld", "csv", "tsv", "svg", "txt", "md",
];

fn hex(byte: u8) -> Option<u8> {
    // Accept only ASCII hexadecimal digits.
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn decode_segment(segment: &str) -> Result<String, &'static str> {
    // Decode exactly once and reject malformed percent escapes and UTF-8.
    let bytes = segment.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let high = bytes.get(i + 1).and_then(|b| hex(*b)).ok_or("invalid_url")?;
            let low = bytes.get(i + 2).and_then(|b| hex(*b)).ok_or("invalid_url")?;
            decoded.push(high * 16 + low);
            i += 3;
        } else {
            decoded.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(decoded).map_err(|_| "invalid_url")
}

pub fn valid_component(value: &str) -> bool {
    // Reject traversal, ambiguous trailing characters and Windows device names.
    if value.is_empty() || value == "." || value == ".."
        || value.ends_with('.') || value.ends_with(' ')
        || value.chars().any(|c| c.is_control() || r#"\/:*?"<>|"#.contains(c))
    {
        return false;
    }
    let stem = value.split('.').next().unwrap_or("").trim_end_matches(' ').to_ascii_uppercase();
    if matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$") {
        return false;
    }
    for prefix in ["COM", "LPT"] {
        if let Some(suffix) = stem.strip_prefix(prefix) {
            if matches!(suffix, "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³") {
                return false;
            }
        }
    }
    true
}

pub fn windows_file_path(url: &str) -> Result<String, &'static str> {
    // Restrict input to file:///X:/...; reject authorities, credentials and UNC URLs.
    if url.chars().any(char::is_control) || url.contains('\\') {
        return Err("invalid_url");
    }
    let prefix = url.get(..8).ok_or("invalid_url")?;
    if !prefix.eq_ignore_ascii_case("file:///") {
        return Err("unsupported_url");
    }

    // Fragments identify positions in a document, not part of the filename.
    let path = url[8..].split('#').next().unwrap_or("");
    if path.contains('?') {
        return Err("invalid_url");
    }
    let mut segments = path.split('/');
    let drive = segments.next().unwrap_or("").as_bytes();
    if drive.len() != 2 || !drive[0].is_ascii_alphabetic() || drive[1] != b':' {
        return Err("invalid_path");
    }

    // Validate each decoded component before joining it into a Windows path.
    let mut result = format!("{}:\\", (drive[0] as char).to_ascii_uppercase());
    let mut count = 0;
    for segment in segments {
        let value = decode_segment(segment)?;
        if !valid_component(&value) {
            return Err("invalid_path");
        }
        if count > 0 {
            result.push('\\');
        }
        result.push_str(&value);
        count += 1;
    }
    if count == 0 {
        return Err("invalid_path");
    }
    Ok(result)
}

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_unicode_and_percent_once() {
        // Preserve encoded hash characters and literal percent sequences in names.
        assert_eq!(windows_file_path("file:///k:/%23%20Bilder/%E6%97%A5%E6%9C%AC%2520.html#section").unwrap(),
            r"K:\# Bilder\日本%20.html");
        assert_eq!(windows_file_path("file:///C:/A B/雨宮.html").unwrap(), r"C:\A B\雨宮.html");
    }

    #[test]
    fn rejects_remote_and_ambiguous_paths() {
        // Reject traversal, device names, ADS, queries and encoded separators.
        for url in [
            "https://example.org/a.html", "file://server/share/a.html",
            "file://user@server/a.html", "file:////server/share/a.html",
            "file:///C:/../a.html", "file:///C:/%2e%2e/a.html",
            "file:///C:/a%2fb.html", "file:///C:/a%5cb.html",
            "file:///C:/a.html:stream", "file:///C:/a%00.html",
            "file:///C:/a%ZZ.html", "file:///C:/a%FF.html",
            "file:///C:/CON.html", "file:///C:/COM¹.html",
            "file:///C:/folder./a.html", "file:///C:/a.html ",
            "file:///C:/a.html?query", "file:///C:/", "file:///C:/a//b.html",
        ] {
            assert!(windows_file_path(url).is_err(), "{url}");
        }
    }

    #[test]
    fn rejects_unsafe_extension_configuration() {
        // Allow ordinary web-source extensions, not executable or wildcard types.
        assert!(DEFAULT_EXTENSIONS.iter().all(|e| valid_extension(e)));
        for e in ["", "*", ".html", "EXE", "cmd", "lnk", "ps1"] {
            assert!(!valid_extension(e));
        }
    }
}
