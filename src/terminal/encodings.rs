//! Wire-format helpers: OSC 7 `file://` URIs and OSC 52 base64 payloads.

/// Parses an OSC 7 `file://` URI into a native filesystem path.
/// Windows: `file:///C:/Users/x` -> `C:\Users\x`, `file://host/share/x` ->
/// `\\host\share\x`. Unix: POSIX separators are preserved (`file:///a/b` ->
/// `/a/b`, `localhost` authority accepted, remote authorities rejected).
pub(super) fn parse_file_uri(uri: &str) -> Option<String> {
    let rest = uri.strip_prefix("file://")?;
    let idx = rest.find('/')?;
    let host = &rest[..idx];
    let path = percent_decode(&rest[idx..]);
    let body = path.strip_prefix('/').unwrap_or(&path);
    if body.is_empty() {
        return None;
    }
    #[cfg(windows)]
    {
        let converted = if host.is_empty() || (body.len() >= 2 && body.as_bytes()[1] == b':') {
            // Local drive path (C:/Users/x), with or without an authority
            body.to_string()
        } else {
            // UNC path: file://server/share/x -> \\server\share\x
            format!("\\\\{host}\\{body}")
        };
        Some(converted.replace('/', "\\"))
    }
    #[cfg(not(windows))]
    {
        // POSIX paths pass through with their separators intact. A remote
        // authority (file://server/share/x) is not a local directory, so it
        // reports None and the previous cwd is kept.
        if host.is_empty() || host.eq_ignore_ascii_case("localhost") {
            Some(format!("/{body}"))
        } else {
            None
        }
    }
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(b) = u8::from_str_radix(
                std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or(""),
                16,
            )
            {
                out.push(b);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub(super) fn decode_base64(input: &[u8]) -> Option<Vec<u8>> {
    fn val(b: u8) -> Option<u8> {
        match b {
            b'A'..=b'Z' => Some(b - b'A'),
            b'a'..=b'z' => Some(b - b'a' + 26),
            b'0'..=b'9' => Some(b - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let filtered: Vec<u8> = input
        .iter()
        .copied()
        .filter(|b| !b.is_ascii_whitespace())
        .collect();
    if filtered.is_empty() {
        return Some(Vec::new());
    }
    let mut out = Vec::with_capacity((filtered.len() * 3) / 4);
    let mut i = 0;
    while i < filtered.len() {
        let b0 = filtered[i];
        let b1 = *filtered.get(i + 1)?;
        let b2 = filtered.get(i + 2).copied().unwrap_or(b'=');
        let b3 = filtered.get(i + 3).copied().unwrap_or(b'=');
        if b0 == b'=' || b1 == b'=' {
            return None;
        }
        let v0 = val(b0)? as u32;
        let v1 = val(b1)? as u32;
        let v2 = if b2 == b'=' { 0 } else { val(b2)? as u32 };
        let v3 = if b3 == b'=' { 0 } else { val(b3)? as u32 };
        let triple = (v0 << 18) | (v1 << 12) | (v2 << 6) | v3;
        out.push(((triple >> 16) & 0xff) as u8);
        if b2 != b'=' {
            out.push(((triple >> 8) & 0xff) as u8);
        }
        if b3 != b'=' {
            out.push((triple & 0xff) as u8);
        }
        i += 4;
    }
    Some(out)
}
    #[test]
    fn file_uri_parsing() {
        #[cfg(windows)]
        {
            assert_eq!(
                parse_file_uri("file:///C:/Users/x"),
                Some("C:\\Users\\x".to_string())
            );
            assert_eq!(
                parse_file_uri("file://DESKTOP/C:/Users/x"),
                Some("C:\\Users\\x".to_string())
            );
            assert_eq!(
                parse_file_uri("file://server/share/x"),
                Some("\\\\server\\share\\x".to_string())
            );
        }
        #[cfg(not(windows))]
        {
            assert_eq!(
                parse_file_uri("file:///Users/x"),
                Some("/Users/x".to_string())
            );
            assert_eq!(
                parse_file_uri("file://localhost/Users/x"),
                Some("/Users/x".to_string())
            );
            assert_eq!(parse_file_uri("file://server/share/x"), None);
        }
        assert_eq!(parse_file_uri("http://example.com/x"), None);
        assert_eq!(parse_file_uri("file:///"), None);
    }
