use serde_json::Value;
use std::collections::BTreeMap;

/// Detected log format for a line.
#[derive(Debug, Clone, PartialEq)]
pub enum LogFormat {
    Json,
    Logfmt,
    Plain,
}

/// A parsed and normalized log line.
#[derive(Debug, Clone)]
pub struct ParsedLine {
    pub format: LogFormat,
    pub raw: String,
    /// Canonical JSON representation (sorted keys) if structured; None for plain text.
    pub canonical: Option<Value>,
}

/// Detect the format of a log line and parse it into a normalized structure.
pub fn parse_line(line: &str) -> ParsedLine {
    let trimmed = line.trim();

    // Try JSON first
    if trimmed.starts_with('{') {
        if let Ok(val) = serde_json::from_str::<Value>(trimmed) {
            let sorted = sort_json_keys(&val);
            return ParsedLine {
                format: LogFormat::Json,
                raw: line.to_string(),
                canonical: Some(sorted),
            };
        }
    }

    // Try logfmt: key=value pairs separated by spaces
    if looks_like_logfmt(trimmed) {
        if let Some(val) = parse_logfmt(trimmed) {
            let sorted = sort_json_keys(&val);
            return ParsedLine {
                format: LogFormat::Logfmt,
                raw: line.to_string(),
                canonical: Some(sorted),
            };
        }
    }

    // Fall back to plain text
    ParsedLine {
        format: LogFormat::Plain,
        raw: line.to_string(),
        canonical: None,
    }
}

/// Recursively sort all object keys in a JSON value.
fn sort_json_keys(value: &Value) -> Value {
    match value {
        Value::Object(map) => {
            let sorted: BTreeMap<String, Value> = map
                .iter()
                .map(|(k, v)| (k.clone(), sort_json_keys(v)))
                .collect();
            // Convert BTreeMap back to serde_json Map preserving sorted order
            let mut new_map = serde_json::Map::new();
            for (k, v) in sorted {
                new_map.insert(k, v);
            }
            Value::Object(new_map)
        }
        Value::Array(arr) => Value::Array(arr.iter().map(sort_json_keys).collect()),
        other => other.clone(),
    }
}

/// Heuristic: does this line look like logfmt? (contains key=value pairs)
fn looks_like_logfmt(line: &str) -> bool {
    if line.is_empty() {
        return false;
    }
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() < 2 {
        return false;
    }
    let kv_count = parts.iter().filter(|p| p.contains('=')).count();
    // At least half the tokens should be key=value pairs
    kv_count * 2 >= parts.len()
}

/// Parse a logfmt line into a JSON Value (object).
fn parse_logfmt(line: &str) -> Option<Value> {
    let mut map = serde_json::Map::new();
    let mut remaining = line.trim();

    while !remaining.is_empty() {
        // Skip whitespace
        remaining = remaining.trim_start();
        if remaining.is_empty() {
            break;
        }

        // Find key
        let eq_pos = remaining.find('=')?;
        let key = &remaining[..eq_pos];
        remaining = &remaining[eq_pos + 1..];

        // Parse value
        let value = if remaining.starts_with('"') {
            // Quoted value
            remaining = &remaining[1..];
            let end = remaining.find('"').unwrap_or(remaining.len());
            let val = &remaining[..end];
            remaining = if end < remaining.len() {
                &remaining[end + 1..]
            } else {
                ""
            };
            val.to_string()
        } else {
            // Unquoted value — ends at next space
            let end = remaining.find(' ').unwrap_or(remaining.len());
            let val = &remaining[..end];
            remaining = if end < remaining.len() {
                &remaining[end..]
            } else {
                ""
            };
            val.to_string()
        };

        map.insert(key.to_string(), Value::String(value));
    }

    if map.is_empty() {
        None
    } else {
        Some(Value::Object(map))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_json() {
        let line = r#"{"level":"info","msg":"hello","ts":"2024-01-01T00:00:00Z"}"#;
        let parsed = parse_line(line);
        assert_eq!(parsed.format, LogFormat::Json);
        assert!(parsed.canonical.is_some());
    }

    #[test]
    fn test_parse_logfmt() {
        let line = r#"level=info msg="hello world" ts=2024-01-01T00:00:00Z"#;
        let parsed = parse_line(line);
        assert_eq!(parsed.format, LogFormat::Logfmt);
        let obj = parsed.canonical.unwrap();
        let map = obj.as_object().unwrap();
        assert_eq!(map["level"], Value::String("info".into()));
        assert_eq!(map["msg"], Value::String("hello world".into()));
    }

    #[test]
    fn test_parse_plain() {
        let line = "Just a plain log message with no structure";
        let parsed = parse_line(line);
        assert_eq!(parsed.format, LogFormat::Plain);
        assert!(parsed.canonical.is_none());
    }

    #[test]
    fn test_json_key_sorting() {
        let line = r#"{"z":"last","a":"first","m":"middle"}"#;
        let parsed = parse_line(line);
        let canonical = parsed.canonical.unwrap();
        let keys: Vec<&String> = canonical
            .as_object()
            .unwrap()
            .keys()
            .collect();
        assert_eq!(keys, vec!["a", "m", "z"]);
    }
}
