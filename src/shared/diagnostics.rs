//! Temporary local diagnostics for public test builds. Logs stay on this device and are never
//! uploaded automatically. Do not add page content, complete URLs, credentials, or form data here.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_LOG_BYTES: u64 = 2 * 1024 * 1024;
const LOG_FILE_NAME: &str = "doxaiz-diagnostics.log";

static LOG_PATH: OnceLock<Option<PathBuf>> = OnceLock::new();
static LOG_LOCK: Mutex<()> = Mutex::new(());

/// Start the local logger and return its path, if a writable diagnostics directory is available.
pub fn initialize() -> Option<PathBuf> {
    let path = LOG_PATH.get_or_init(create_log_file);
    if let Some(path) = path {
        record("app.logging_enabled", "local_file=true upload=false");
        Some(path.clone())
    } else {
        None
    }
}

/// Record a single sanitized line. Callers must only pass non-sensitive diagnostic fields.
pub fn record(event: &str, details: &str) {
    let Some(Some(path)) = LOG_PATH.get() else {
        return;
    };
    let Ok(_guard) = LOG_LOCK.lock() else {
        return;
    };

    let Ok(metadata) = fs::metadata(path) else {
        return;
    };
    if metadata.len() >= MAX_LOG_BYTES {
        let previous = path.with_extension("log.1");
        let _ = fs::remove_file(&previous);
        if fs::rename(path, previous).is_err() {
            return;
        }
    }

    let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) else {
        return;
    };
    let timestamp_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or_default();
    let event = one_line(event);
    let details = one_line(details);
    let _ = writeln!(file, "{timestamp_ms} {event} {details}");
}

/// Return a URL's scheme and authority only; strip credentials, path, query, and fragment.
pub fn url_origin(url: &str) -> String {
    if let Some((scheme, remainder)) = url.split_once("://") {
        let authority = remainder
            .split(['/', '?', '#'])
            .next()
            .unwrap_or_default();
        let authority = authority.rsplit('@').next().unwrap_or_default();
        if authority.is_empty() {
            return one_line(scheme);
        }
        return format!("{}://{}", one_line(scheme), one_line(authority));
    }

    url.split_once(':')
        .map(|(scheme, _)| format!("{}:", one_line(scheme)))
        .unwrap_or_else(|| "unknown:".to_owned())
}

fn create_log_file() -> Option<PathBuf> {
    let mut directories = Vec::new();
    if let Some(local_app_data) = std::env::var_os("LOCALAPPDATA") {
        directories.push(PathBuf::from(local_app_data).join("Doxaiz").join("Logs"));
    }
    if let Some(state_home) = std::env::var_os("XDG_STATE_HOME") {
        directories.push(PathBuf::from(state_home).join("doxaiz").join("logs"));
    }
    directories.push(std::env::temp_dir().join("Doxaiz").join("Logs"));

    for directory in directories {
        if fs::create_dir_all(&directory).is_err() {
            continue;
        }
        let path = directory.join(LOG_FILE_NAME);
        if OpenOptions::new().create(true).append(true).open(&path).is_ok() {
            return Some(path);
        }
    }
    None
}

fn one_line(value: &str) -> String {
    value
        .chars()
        .take(512)
        .map(|character| {
            if character.is_control() {
                ' '
            } else {
                character
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::url_origin;

    #[test]
    fn strips_credentials_and_url_suffixes() {
        assert_eq!(
            url_origin("https://user:secret@example.test:8443/private?q=secret#fragment"),
            "https://example.test:8443"
        );
    }

    #[test]
    fn keeps_only_the_scheme_for_non_authority_urls() {
        assert_eq!(url_origin("about:blank"), "about:");
        assert_eq!(url_origin("data:text/html,private-content"), "data:");
    }
}
