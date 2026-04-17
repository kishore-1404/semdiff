use crate::masker::EntropyMasker;
use crate::parser;
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read};
use xxhash_rust::xxh3::xxh3_64;

/// A masked log entry with its hash and original text.
#[derive(Debug, Clone)]
pub struct MaskedEntry {
    pub line_number: usize,
    pub original: String,
    pub masked: String,
    pub hash: u64,
}

/// Result of a semantic diff between two log streams.
pub struct DiffResult {
    /// Lines only in the source (removed).
    pub only_in_source: Vec<MaskedEntry>,
    /// Lines only in the target (added).
    pub only_in_target: Vec<MaskedEntry>,
    /// Lines present in both (with structural equivalence).
    pub common_count: usize,
}

/// Result of anomaly extraction.
pub struct AnomalyResult {
    /// Target log entries with no structural equivalent in the baseline.
    pub anomalies: Vec<MaskedEntry>,
    /// Total lines in baseline.
    pub baseline_count: usize,
    /// Total lines in target.
    pub target_count: usize,
}

/// Process a readable stream into masked entries, streaming line-by-line.
pub fn process_stream<R: Read>(reader: R, masker: &EntropyMasker) -> Vec<MaskedEntry> {
    let buf = BufReader::new(reader);
    let mut entries = Vec::new();

    for (i, line_result) in buf.lines().enumerate() {
        let line = match line_result {
            Ok(l) => l,
            Err(_) => continue,
        };

        if line.trim().is_empty() {
            continue;
        }

        let parsed = parser::parse_line(&line);
        let masked = if let Some(canonical) = &parsed.canonical {
            let masked_json = masker.mask_json(canonical);
            // Serialize to canonical string for hashing
            serde_json::to_string(&masked_json).unwrap_or_else(|_| masker.mask_value(&line))
        } else {
            masker.mask_value(&line)
        };

        let hash = xxh3_64(masked.as_bytes());

        entries.push(MaskedEntry {
            line_number: i + 1,
            original: line,
            masked,
            hash,
        });
    }

    entries
}

/// Build a frequency map of masked hashes from entries.
fn build_freq_map(entries: &[MaskedEntry]) -> HashMap<u64, usize> {
    let mut map = HashMap::new();
    for entry in entries {
        *map.entry(entry.hash).or_insert(0) += 1;
    }
    map
}

/// Perform a semantic diff between source and target log streams.
pub fn semantic_diff<R1: Read, R2: Read>(
    source: R1,
    target: R2,
    masker: &EntropyMasker,
) -> DiffResult {
    let source_entries = process_stream(source, masker);
    let target_entries = process_stream(target, masker);

    let mut source_freq = build_freq_map(&source_entries);
    let mut target_freq = build_freq_map(&target_entries);

    // Find common hashes and subtract
    let mut common_count = 0;
    let all_hashes: Vec<u64> = source_freq.keys().copied().collect();
    for hash in all_hashes {
        let sc = source_freq.get(&hash).copied().unwrap_or(0);
        let tc = target_freq.get(&hash).copied().unwrap_or(0);
        let shared = sc.min(tc);
        common_count += shared;
        if let Some(v) = source_freq.get_mut(&hash) {
            *v = v.saturating_sub(shared);
        }
        if let Some(v) = target_freq.get_mut(&hash) {
            *v = v.saturating_sub(shared);
        }
    }

    // Collect entries that remain (unique to each side)
    let mut only_in_source = Vec::new();
    let mut source_remaining: HashMap<u64, usize> = HashMap::new();
    for entry in &source_entries {
        let remaining = source_freq.get(&entry.hash).copied().unwrap_or(0);
        let used = source_remaining.entry(entry.hash).or_insert(0);
        if *used < remaining {
            only_in_source.push(entry.clone());
            *used += 1;
        }
    }

    let mut only_in_target = Vec::new();
    let mut target_remaining: HashMap<u64, usize> = HashMap::new();
    for entry in &target_entries {
        let remaining = target_freq.get(&entry.hash).copied().unwrap_or(0);
        let used = target_remaining.entry(entry.hash).or_insert(0);
        if *used < remaining {
            only_in_target.push(entry.clone());
            *used += 1;
        }
    }

    DiffResult {
        only_in_source,
        only_in_target,
        common_count,
    }
}

/// Extract anomalies: target lines with no structural equivalent in the baseline.
pub fn extract_anomalies<R1: Read, R2: Read>(
    baseline: R1,
    target: R2,
    masker: &EntropyMasker,
) -> AnomalyResult {
    let baseline_entries = process_stream(baseline, masker);
    let target_entries = process_stream(target, masker);

    let baseline_hashes: HashMap<u64, usize> = build_freq_map(&baseline_entries);

    let mut remaining = baseline_hashes.clone();
    let mut anomalies = Vec::new();

    for entry in &target_entries {
        let count = remaining.get(&entry.hash).copied().unwrap_or(0);
        if count > 0 {
            remaining.insert(entry.hash, count - 1);
        } else {
            anomalies.push(entry.clone());
        }
    }

    AnomalyResult {
        anomalies,
        baseline_count: baseline_entries.len(),
        target_count: target_entries.len(),
    }
}

/// Generate a unified text diff between two sets of masked lines.
#[allow(dead_code)]
pub fn unified_text_diff(source: &[MaskedEntry], target: &[MaskedEntry]) -> String {
    use similar::{ChangeTag, TextDiff};

    let source_text: String = source.iter().map(|e| format!("{}\n", &e.masked)).collect();
    let target_text: String = target.iter().map(|e| format!("{}\n", &e.masked)).collect();

    let diff = TextDiff::from_lines(&source_text, &target_text);
    let mut output = String::new();

    for change in diff.iter_all_changes() {
        let sign = match change.tag() {
            ChangeTag::Delete => "-",
            ChangeTag::Insert => "+",
            ChangeTag::Equal => " ",
        };
        output.push_str(&format!("{}{}", sign, change));
    }

    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn test_semantic_diff_identical_except_timestamps() {
        let source = r#"{"level":"info","msg":"started","ts":"2024-01-01T00:00:00Z"}
{"level":"info","msg":"ready","ts":"2024-01-01T00:00:01Z"}"#;
        let target = r#"{"level":"info","msg":"started","ts":"2024-06-15T12:30:00Z"}
{"level":"info","msg":"ready","ts":"2024-06-15T12:30:01Z"}"#;

        let masker = EntropyMasker::new();
        let result = semantic_diff(Cursor::new(source), Cursor::new(target), &masker);

        assert_eq!(result.common_count, 2);
        assert!(result.only_in_source.is_empty());
        assert!(result.only_in_target.is_empty());
    }

    #[test]
    fn test_semantic_diff_with_real_change() {
        let source = r#"{"level":"info","msg":"started","ts":"2024-01-01T00:00:00Z"}
{"level":"info","msg":"ready","ts":"2024-01-01T00:00:01Z"}"#;
        let target = r#"{"level":"info","msg":"started","ts":"2024-06-15T12:30:00Z"}
{"level":"error","msg":"crashed","ts":"2024-06-15T12:30:01Z"}"#;

        let masker = EntropyMasker::new();
        let result = semantic_diff(Cursor::new(source), Cursor::new(target), &masker);

        assert_eq!(result.common_count, 1);
        assert_eq!(result.only_in_source.len(), 1);
        assert_eq!(result.only_in_target.len(), 1);
        assert!(result.only_in_source[0].original.contains("ready"));
        assert!(result.only_in_target[0].original.contains("crashed"));
    }

    #[test]
    fn test_anomaly_extraction() {
        let baseline = r#"{"level":"info","msg":"started","ts":"2024-01-01T00:00:00Z"}
{"level":"info","msg":"ready","ts":"2024-01-01T00:00:01Z"}"#;
        let target = r#"{"level":"info","msg":"started","ts":"2024-06-15T12:30:00Z"}
{"level":"error","msg":"OOM killed","ts":"2024-06-15T12:30:01Z"}
{"level":"info","msg":"ready","ts":"2024-06-15T12:30:02Z"}"#;

        let masker = EntropyMasker::new();
        let result = extract_anomalies(Cursor::new(baseline), Cursor::new(target), &masker);

        assert_eq!(result.anomalies.len(), 1);
        assert!(result.anomalies[0].original.contains("OOM killed"));
    }
}
