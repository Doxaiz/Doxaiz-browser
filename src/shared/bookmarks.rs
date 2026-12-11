//! Small, local-only bookmark store. Only ordinary HTTP(S) URLs are persisted; credentials and
//! page contents are never written to this file.

use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::PathBuf;

pub const MAX_BOOKMARKS: usize = 500;
const MAX_TITLE_CHARS: usize = 256;
const MAX_URL_BYTES: usize = 4096;
const FILE_NAME: &str = "Bookmarks.tsv";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bookmark {
    pub title: String,
    pub url: String,
}

pub fn is_bookmarkable_url(url: &str) -> bool {
    if url.len() > MAX_URL_BYTES || url.chars().any(char::is_control) {
        return false;
    }
    let Some((scheme, remainder)) = url.split_once("://") else {
        return false;
    };
    if !scheme.eq_ignore_ascii_case("http") && !scheme.eq_ignore_ascii_case("https") {
        return false;
    }
    let authority = remainder.split(['/', '?', '#']).next().unwrap_or_default();
    !authority.is_empty()
        && !authority.contains('@')
        && !authority.chars().any(char::is_whitespace)
}

pub fn load() -> Vec<Bookmark> {
    let Some(path) = store_path() else {
        return Vec::new();
    };
    fs::read_to_string(path)
        .map(|contents| parse_bookmarks(&contents))
        .unwrap_or_default()
}

pub fn save(bookmarks: &[Bookmark]) -> io::Result<()> {
    let path = store_path().ok_or_else(|| {
        io::Error::new(io::ErrorKind::NotFound, "no user data directory is available")
    })?;
    let Some(parent) = path.parent() else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "bookmark path has no parent directory",
        ));
    };
    fs::create_dir_all(parent)?;

    let mut contents = String::from("# Doxaiz bookmarks v1\n");
    for bookmark in bookmarks.iter().take(MAX_BOOKMARKS) {
        if !is_bookmarkable_url(&bookmark.url)
            || bookmark.title.trim().is_empty()
            || bookmark.title.chars().any(char::is_control)
            || bookmark.title.chars().count() > MAX_TITLE_CHARS
        {
            continue;
        }
        contents.push_str(&encode_field(bookmark.title.trim()));
        contents.push('\t');
        contents.push_str(&encode_field(&bookmark.url));
        contents.push('\n');
    }

    let mut file = OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(path)?;
    file.write_all(contents.as_bytes())?;
    file.flush()
}

fn store_path() -> Option<PathBuf> {
    if let Some(local_app_data) = std::env::var_os("LOCALAPPDATA") {
        return Some(PathBuf::from(local_app_data).join("Doxaiz").join(FILE_NAME));
    }
    if let Some(data_home) = std::env::var_os("XDG_DATA_HOME") {
        return Some(PathBuf::from(data_home).join("doxaiz").join(FILE_NAME));
    }
    std::env::var_os("HOME").map(|home| {
        PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("doxaiz")
            .join(FILE_NAME)
    })
}

fn parse_bookmarks(contents: &str) -> Vec<Bookmark> {
    let mut bookmarks = Vec::new();
    let mut seen = HashSet::new();
    for line in contents.lines().take(MAX_BOOKMARKS.saturating_mul(2)) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((title, url)) = line.split_once('\t') else {
            continue;
        };
        let (Some(title), Some(url)) = (decode_field(title), decode_field(url)) else {
            continue;
        };
        if title.trim().is_empty()
            || title.chars().any(char::is_control)
            || title.chars().count() > MAX_TITLE_CHARS
            || !is_bookmarkable_url(&url)
            || !seen.insert(url.clone())
        {
            continue;
        }
        bookmarks.push(Bookmark {
            title: title.trim().to_owned(),
            url,
        });
        if bookmarks.len() == MAX_BOOKMARKS {
            break;
        }
    }
    bookmarks
}

fn encode_field(value: &str) -> String {
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            encoded.push(byte as char);
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

fn decode_field(value: &str) -> Option<String> {
    let bytes = value.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            let high = *bytes.get(index + 1)?;
            let low = *bytes.get(index + 2)?;
            decoded.push((hex_value(high)? << 4) | hex_value(low)?);
            index += 3;
        } else {
            decoded.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(decoded).ok()
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{Bookmark, encode_field, is_bookmarkable_url, parse_bookmarks};

    #[test]
    fn accepts_http_sites_but_rejects_credentials_and_internal_schemes() {
        assert!(is_bookmarkable_url("https://example.com/path?q=one"));
        assert!(is_bookmarkable_url("http://localhost:8080"));
        assert!(!is_bookmarkable_url("about:blank"));
        assert!(!is_bookmarkable_url("data:text/html,private"));
        assert!(!is_bookmarkable_url("javascript:alert(1)"));
        assert!(!is_bookmarkable_url("https://user:secret@example.com/"));
        assert!(!is_bookmarkable_url("https://example.com/a\nb"));
    }

    #[test]
    fn parses_unicode_fields_and_skips_bad_or_duplicate_records() {
        let title = encode_field("Яндекс домой");
        let url = encode_field("https://example.com/a?b=к");
        let contents = format!(
            "# Doxaiz bookmarks v1\n{title}\t{url}\nbad\n{}\t{}\n",
            encode_field("duplicate"),
            encode_field("https://example.com/a?b=к")
        );
        assert_eq!(
            parse_bookmarks(&contents),
            vec![Bookmark {
                title: "Яндекс домой".to_owned(),
                url: "https://example.com/a?b=к".to_owned(),
            }]
        );
    }
}
