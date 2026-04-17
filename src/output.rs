use crate::differ::{AnomalyResult, DiffResult, MaskedEntry};
use std::io::{self, Write};

// ANSI color codes
const RED: &str = "\x1b[31m";
const GREEN: &str = "\x1b[32m";
const YELLOW: &str = "\x1b[33m";
const CYAN: &str = "\x1b[36m";
const DIM: &str = "\x1b[2m";
const BOLD: &str = "\x1b[1m";
const RESET: &str = "\x1b[0m";

/// Whether to use color output.
pub fn should_use_color() -> bool {
    libc_isatty()
}

fn libc_isatty() -> bool {
    // Simple check: try to detect TTY
    std::env::var("NO_COLOR").is_err() && std::env::var("TERM").is_ok()
}

pub struct OutputConfig {
    pub color: bool,
    pub show_masked: bool,
    pub show_line_numbers: bool,
}

impl Default for OutputConfig {
    fn default() -> Self {
        Self {
            color: should_use_color(),
            show_masked: false,
            show_line_numbers: true,
        }
    }
}

impl OutputConfig {
    fn red(&self, s: &str) -> String {
        if self.color { format!("{RED}{s}{RESET}") } else { s.to_string() }
    }
    fn green(&self, s: &str) -> String {
        if self.color { format!("{GREEN}{s}{RESET}") } else { s.to_string() }
    }
    fn yellow(&self, s: &str) -> String {
        if self.color { format!("{YELLOW}{s}{RESET}") } else { s.to_string() }
    }
    fn cyan(&self, s: &str) -> String {
        if self.color { format!("{CYAN}{s}{RESET}") } else { s.to_string() }
    }
    fn dim(&self, s: &str) -> String {
        if self.color { format!("{DIM}{s}{RESET}") } else { s.to_string() }
    }
    fn bold(&self, s: &str) -> String {
        if self.color { format!("{BOLD}{s}{RESET}") } else { s.to_string() }
    }

    fn format_entry(&self, prefix: &str, entry: &MaskedEntry, color_fn: fn(&Self, &str) -> String) -> String {
        let content = if self.show_masked { &entry.masked } else { &entry.original };
        let line_info = if self.show_line_numbers {
            format!("L{}: ", entry.line_number)
        } else {
            String::new()
        };
        color_fn(self, &format!("{prefix} {line_info}{content}"))
    }
}

/// Print the result of a semantic diff.
pub fn print_diff(result: &DiffResult, source_name: &str, target_name: &str, config: &OutputConfig) {
    let mut out = io::stdout().lock();

    // Header
    let _ = writeln!(out, "{}", config.bold(&format!(
        "--- {} (source: {} lines masked)",
        source_name,
        result.only_in_source.len() + result.common_count
    )));
    let _ = writeln!(out, "{}", config.bold(&format!(
        "+++ {} (target: {} lines masked)",
        target_name,
        result.only_in_target.len() + result.common_count
    )));
    let _ = writeln!(out);

    // Summary
    let _ = writeln!(out, "{}", config.dim(&format!(
        "  {} structurally identical lines hidden",
        result.common_count
    )));
    let _ = writeln!(out);

    if result.only_in_source.is_empty() && result.only_in_target.is_empty() {
        let _ = writeln!(out, "{}", config.green("✓ No semantic differences found. Logs are structurally identical."));
        return;
    }

    // Show removed lines
    if !result.only_in_source.is_empty() {
        let _ = writeln!(out, "{}", config.cyan(&format!(
            "── Removed ({} lines) ──",
            result.only_in_source.len()
        )));
        for entry in &result.only_in_source {
            let _ = writeln!(out, "{}", config.format_entry("-", entry, OutputConfig::red));
        }
        let _ = writeln!(out);
    }

    // Show added lines
    if !result.only_in_target.is_empty() {
        let _ = writeln!(out, "{}", config.cyan(&format!(
            "── Added ({} lines) ──",
            result.only_in_target.len()
        )));
        for entry in &result.only_in_target {
            let _ = writeln!(out, "{}", config.format_entry("+", entry, OutputConfig::green));
        }
    }
}

/// Print anomaly extraction results.
pub fn print_anomalies(result: &AnomalyResult, baseline_name: &str, target_name: &str, config: &OutputConfig) {
    let mut out = io::stdout().lock();

    let _ = writeln!(out, "{}", config.bold("Anomaly Extraction Report"));
    let _ = writeln!(out, "{}", config.dim(&format!(
        "  Baseline: {} ({} lines)",
        baseline_name, result.baseline_count
    )));
    let _ = writeln!(out, "{}", config.dim(&format!(
        "  Target:   {} ({} lines)",
        target_name, result.target_count
    )));
    let _ = writeln!(out);

    if result.anomalies.is_empty() {
        let _ = writeln!(out, "{}", config.green(
            "✓ No anomalies found. All target entries have structural equivalents in the baseline."
        ));
        return;
    }

    let _ = writeln!(out, "{}", config.yellow(&format!(
        "⚠ {} anomalous entries found in target:",
        result.anomalies.len()
    )));
    let _ = writeln!(out);

    for entry in &result.anomalies {
        let content = if config.show_masked { &entry.masked } else { &entry.original };
        let line_info = if config.show_line_numbers {
            config.dim(&format!("[L{}] ", entry.line_number))
        } else {
            String::new()
        };
        let _ = writeln!(out, "  {}{}", line_info, config.yellow(content));
    }
}
