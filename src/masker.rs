use once_cell::sync::Lazy;
use regex::Regex;

/// Compiled regex patterns for detecting high-entropy dynamic fields.
/// Order matters: more specific patterns first to avoid partial matches.
static PATTERNS: Lazy<Vec<(&'static str, Regex)>> = Lazy::new(|| {
    vec![
        // ISO-8601 timestamps (various precisions)
        (
            "<TIMESTAMP>",
            Regex::new(
                r"\d{4}-\d{2}-\d{2}[T ]\d{2}:\d{2}:\d{2}(?:\.\d+)?(?:Z|[+-]\d{2}:?\d{2})?"
            ).unwrap(),
        ),
        // Unix timestamps (seconds or milliseconds)
        (
            "<UNIX_TS>",
            Regex::new(r"\b1[6-9]\d{8}(?:\d{3})?\b").unwrap(),
        ),
        // UUIDs (v1-v5, any case)
        (
            "<UUID>",
            Regex::new(
                r"[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}"
            ).unwrap(),
        ),
        // IPv6 addresses (simplified — common forms)
        (
            "<IPV6>",
            Regex::new(r"(?:[0-9a-fA-F]{1,4}:){7}[0-9a-fA-F]{1,4}|(?:[0-9a-fA-F]{1,4}:){1,7}:|::(?:[0-9a-fA-F]{1,4}:){0,5}[0-9a-fA-F]{1,4}").unwrap(),
        ),
        // IPv4 addresses
        (
            "<IPV4>",
            Regex::new(
                r"\b(?:(?:25[0-5]|2[0-4]\d|[01]?\d\d?)\.){3}(?:25[0-5]|2[0-4]\d|[01]?\d\d?)\b"
            ).unwrap(),
        ),
        // Hex memory pointers (0x...)
        (
            "<HEX_PTR>",
            Regex::new(r"\b0x[0-9a-fA-F]{6,16}\b").unwrap(),
        ),
        // Long hex strings (SHA-like hashes, session tokens)
        (
            "<HEX>",
            Regex::new(r"\b[0-9a-fA-F]{16,64}\b").unwrap(),
        ),
        // Port numbers in common patterns like :8080, :443
        (
            "<PORT>",
            Regex::new(r":(\d{2,5})\b").unwrap(),
        ),
    ]
});

/// Known dynamic key names commonly found in structured logs.
static DYNAMIC_KEYS: Lazy<Vec<&'static str>> = Lazy::new(|| {
    vec![
        "timestamp", "ts", "time", "t", "date", "datetime",
        "request_id", "req_id", "trace_id", "span_id", "correlation_id",
        "duration", "elapsed", "latency", "response_time",
        "pid", "tid", "thread_id", "process_id",
        "hostname", "host", "instance_id", "pod_name",
        "session_id", "token",
    ]
});

pub struct EntropyMasker {
    mask_known_keys: bool,
}

impl EntropyMasker {
    pub fn new() -> Self {
        Self {
            mask_known_keys: true,
        }
    }

    /// Mask all high-entropy dynamic values in a raw string using regex heuristics.
    pub fn mask_value(&self, input: &str) -> String {
        let mut result = input.to_string();
        for (replacement, pattern) in PATTERNS.iter() {
            result = pattern.replace_all(&result, *replacement).into_owned();
        }
        result
    }

    /// Mask a JSON value recursively, also masking known dynamic key names.
    pub fn mask_json(&self, value: &serde_json::Value) -> serde_json::Value {
        match value {
            serde_json::Value::Object(map) => {
                let mut new_map = serde_json::Map::new();
                // Keys are collected and sorted alphabetically for canonical ordering
                let mut keys: Vec<&String> = map.keys().collect();
                keys.sort();
                for key in keys {
                    let v = &map[key];
                    let key_lower = key.to_lowercase();
                    if self.mask_known_keys
                        && DYNAMIC_KEYS.iter().any(|dk| key_lower == *dk)
                    {
                        new_map.insert(key.clone(), serde_json::Value::String("<MASKED>".into()));
                    } else {
                        new_map.insert(key.clone(), self.mask_json(v));
                    }
                }
                serde_json::Value::Object(new_map)
            }
            serde_json::Value::Array(arr) => {
                serde_json::Value::Array(arr.iter().map(|v| self.mask_json(v)).collect())
            }
            serde_json::Value::String(s) => {
                serde_json::Value::String(self.mask_value(s))
            }
            other => other.clone(),
        }
    }
}

impl Default for EntropyMasker {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mask_uuid() {
        let m = EntropyMasker::new();
        let input = "id=550e8400-e29b-41d4-a716-446655440000";
        let result = m.mask_value(input);
        assert!(result.contains("<UUID>"));
        assert!(!result.contains("550e8400"));
    }

    #[test]
    fn test_mask_timestamp() {
        let m = EntropyMasker::new();
        let input = "time=2024-01-15T14:30:00.123Z";
        let result = m.mask_value(input);
        assert!(result.contains("<TIMESTAMP>"));
    }

    #[test]
    fn test_mask_ipv4() {
        let m = EntropyMasker::new();
        let input = "src=192.168.1.100";
        let result = m.mask_value(input);
        assert!(result.contains("<IPV4>"));
    }

    #[test]
    fn test_mask_hex_pointer() {
        let m = EntropyMasker::new();
        let input = "ptr=0x7fff5fbff8a0";
        let result = m.mask_value(input);
        assert!(result.contains("<HEX_PTR>"));
    }

    #[test]
    fn test_mask_json_known_keys() {
        let m = EntropyMasker::new();
        let json: serde_json::Value = serde_json::json!({
            "level": "info",
            "timestamp": "2024-01-15T14:30:00Z",
            "request_id": "abc-123",
            "message": "ok"
        });
        let masked = m.mask_json(&json);
        let obj = masked.as_object().unwrap();
        assert_eq!(obj["timestamp"], serde_json::Value::String("<MASKED>".into()));
        assert_eq!(obj["request_id"], serde_json::Value::String("<MASKED>".into()));
        assert_eq!(obj["level"], serde_json::Value::String("info".into()));
    }

    #[test]
    fn test_json_key_sorting() {
        let m = EntropyMasker::new();
        let json: serde_json::Value = serde_json::json!({
            "zebra": "z",
            "alpha": "a",
            "middle": "m"
        });
        let masked = m.mask_json(&json);
        let keys: Vec<&String> = masked.as_object().unwrap().keys().collect();
        assert_eq!(keys, vec!["alpha", "middle", "zebra"]);
    }
}
