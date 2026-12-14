use serde_json::{json, Value};
use std::fs::{create_dir_all, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

const MAX_ROWS_PER_PAYLOAD: usize = 100;
const MAX_ROW_BYTES: usize = 4096;
const MAX_PAYLOAD_BYTES: usize = 16_384;

fn mode() -> String {
    std::env::var("WWV_INGEST_QUARANTINE_MODE")
        .unwrap_or_else(|_| "row".into())
        .to_ascii_lowercase()
}

fn enabled() -> bool {
    if cfg!(test) && std::env::var("WWV_INGEST_QUARANTINE_MODE").is_err() {
        return false;
    }
    !matches!(mode().as_str(), "off" | "disabled" | "false" | "0")
}

fn root() -> PathBuf {
    std::env::var("WWV_INGEST_QUARANTINE_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("runtime/ingest-quarantine"))
}

fn sanitize(id: &str) -> String {
    id.chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '_') {
                ch
            } else {
                '_'
            }
        })
        .collect()
}

fn day_file(plugin_id: &str) -> PathBuf {
    root()
        .join(sanitize(plugin_id))
        .join(format!("{}.jsonl", chrono::Utc::now().format("%Y%m%d")))
}

fn truncate_utf8(value: &mut String, cap: usize) {
    if value.len() <= cap {
        return;
    }
    let boundary = value
        .char_indices()
        .map(|(index, _)| index)
        .take_while(|index| *index <= cap)
        .last()
        .unwrap_or(0);
    value.truncate(boundary);
}

fn append_jsonl(path: PathBuf, value: &Value) {
    let directory = path.parent().map(PathBuf::from).unwrap_or_else(root);
    if create_dir_all(directory).is_err() {
        return;
    }
    let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) else {
        return;
    };
    let mut line = value.to_string();
    if line.len() > MAX_PAYLOAD_BYTES {
        line = json!({
            "ts": chrono::Utc::now().to_rfc3339(),
            "pluginId": value.get("pluginId").cloned().unwrap_or(Value::Null),
            "rowIndex": value.get("rowIndex").cloned().unwrap_or(Value::Null),
            "reason": "quarantine-entry-oversized",
            "originalReason": value.get("reason").cloned().unwrap_or(Value::Null),
            "originalBytes": line.len(),
        })
        .to_string();
    }
    let _ = file.write_all(line.as_bytes());
    let _ = file.write_all(b"\n");
}

pub struct RowQuarantine<'a> {
    plugin_id: &'a str,
    malformed_rows: usize,
    written: usize,
}

impl<'a> RowQuarantine<'a> {
    pub fn new(plugin_id: &'a str) -> Self {
        Self {
            plugin_id,
            malformed_rows: 0,
            written: 0,
        }
    }

    pub fn note(&mut self, row_index: usize, reason: &str, row: &Value) {
        self.malformed_rows += 1;
        if !enabled() || self.written >= MAX_ROWS_PER_PAYLOAD {
            return;
        }
        let mut rendered = row.to_string();
        let structured = rendered.len() <= MAX_ROW_BYTES;
        if !structured {
            truncate_utf8(&mut rendered, MAX_ROW_BYTES);
            rendered.push_str("…truncated");
        }
        append_jsonl(
            day_file(self.plugin_id),
            &json!({
                "ts": chrono::Utc::now().to_rfc3339(),
                "pluginId": self.plugin_id,
                "rowIndex": row_index,
                "reason": reason,
                "row": if structured { row.clone() } else { Value::String(rendered) },
                "rowTruncated": !structured,
            }),
        );
        self.written += 1;
    }

    pub fn note_error(&mut self, row_index: usize, reason: &str, error: impl std::fmt::Display) {
        self.note(row_index, reason, &json!({"parseError": error.to_string()}));
    }

    pub fn malformed_rows(&self) -> usize {
        self.malformed_rows
    }
}

pub fn quarantine_payload(plugin_id: &str, error: &str, bytes: &[u8], secrets: &[String]) {
    if !enabled() {
        return;
    }
    let cap = bytes.len().min(MAX_PAYLOAD_BYTES);
    let mut prefix = String::from_utf8_lossy(&bytes[..cap]).into_owned();
    for secret in secrets {
        prefix = prefix.replace(secret.as_str(), "[redacted]");
    }
    append_jsonl(
        day_file(plugin_id),
        &json!({
            "ts": chrono::Utc::now().to_rfc3339(),
            "pluginId": plugin_id,
            "reason": "malformed-payload",
            "error": error,
            "payloadBytes": bytes.len(),
            "payloadPrefixUtf8": prefix,
            "truncated": bytes.len() > cap,
        }),
    );
}

#[cfg(test)]
pub(crate) fn quarantine_test_lock() -> &'static std::sync::Mutex<()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    &LOCK
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_quarantine_writes_capped_jsonl() {
        let _guard = quarantine_test_lock().lock().unwrap();
        let dir = std::env::temp_dir().join(format!(
            "wwv-quarantine-test-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::env::set_var("WWV_INGEST_QUARANTINE_DIR", &dir);
        std::env::set_var("WWV_INGEST_QUARANTINE_MODE", "row");
        let mut quarantine = RowQuarantine::new("earth.test");
        quarantine.note(3, "invalid-coordinates", &json!({"lat":"bad"}));
        let files = std::fs::read_dir(dir.join("earth.test")).unwrap().count();
        assert_eq!(files, 1);
        let content = std::fs::read_to_string(
            std::fs::read_dir(dir.join("earth.test"))
                .unwrap()
                .next()
                .unwrap()
                .unwrap()
                .path(),
        )
        .unwrap();
        assert!(content.contains("invalid-coordinates"));
        assert!(content.contains("rowIndex"));
        std::env::remove_var("WWV_INGEST_QUARANTINE_DIR");
        std::env::remove_var("WWV_INGEST_QUARANTINE_MODE");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn payload_quarantine_redacts_declared_secret_values() {
        let _guard = quarantine_test_lock().lock().unwrap();
        let dir = std::env::temp_dir().join(format!(
            "wwv-payload-quarantine-test-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::env::set_var("WWV_INGEST_QUARANTINE_DIR", &dir);
        std::env::set_var("WWV_INGEST_QUARANTINE_MODE", "row");
        quarantine_payload(
            "earth.secret-test",
            "invalid JSON",
            br#"{"api_key":"secret-value","row":1}"#,
            &["secret-value".to_owned()],
        );
        let file = std::fs::read_dir(dir.join("earth.secret-test"))
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        let content = std::fs::read_to_string(file).unwrap();
        assert!(content.contains("[redacted]"));
        assert!(!content.contains("secret-value"));
        std::env::remove_var("WWV_INGEST_QUARANTINE_DIR");
        std::env::remove_var("WWV_INGEST_QUARANTINE_MODE");
        let _ = std::fs::remove_dir_all(dir);
    }
    #[test]
    fn oversized_entries_are_replaced_with_valid_jsonl_diagnostics() {
        let _guard = quarantine_test_lock().lock().unwrap();
        let dir = std::env::temp_dir().join(format!(
            "wwv-oversized-quarantine-test-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::env::set_var("WWV_INGEST_QUARANTINE_DIR", &dir);
        std::env::set_var("WWV_INGEST_QUARANTINE_MODE", "row");
        let bytes = vec![b'"'; MAX_PAYLOAD_BYTES];
        quarantine_payload("earth.oversized-test", "invalid JSON", &bytes, &[]);
        let file = std::fs::read_dir(dir.join("earth.oversized-test"))
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        let content = std::fs::read_to_string(file).unwrap();
        let line = content.lines().next().unwrap();
        let parsed: Value = serde_json::from_str(line).unwrap();
        assert_eq!(parsed["reason"], "quarantine-entry-oversized");
        assert!(parsed["originalBytes"].as_u64().unwrap() > MAX_PAYLOAD_BYTES as u64);
        std::env::remove_var("WWV_INGEST_QUARANTINE_DIR");
        std::env::remove_var("WWV_INGEST_QUARANTINE_MODE");
        let _ = std::fs::remove_dir_all(dir);
    }
}
