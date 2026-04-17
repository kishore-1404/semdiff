# semdiff

**Semantically compare structured logs by automatically masking dynamic fields.**

Traditional `diff` is useless on production logs — every line has unique timestamps, UUIDs, IPs, and trace IDs. SemDiff automatically detects and strips that noise, then shows you only the **real structural differences** between two log files. Zero config required.

## Install

```bash
# From crates.io
cargo install semdiff

# From source
git clone https://github.com/semdiff/semdiff && cd semdiff
cargo install --path .

# macOS (Homebrew)
brew tap semdiff/tap
brew install semdiff
```

## Quick Start

```bash
# Compare two log files — timestamps, UUIDs, IPs are masked automatically
semdiff good.log bad.log

# Find anomalies: entries in bad.log with no structural match in good.log
semdiff anomalies -b good.log bad.log

# Pipe from stdin
kubectl logs deploy/api-v2 | semdiff baseline.log -
```

## What It Does

Given a "good" deploy log and a "bad" deploy log full of different timestamps, request IDs, and pod IPs, SemDiff:

1. **Auto-detects dynamic fields** — ISO-8601 timestamps, UUIDs, IPv4/IPv6, hex pointers, long hex strings, and common key names like `timestamp`, `request_id`, `trace_id`, etc.
2. **Normalizes structure** — Sorts JSON keys alphabetically so key ordering differences don't create false positives.
3. **Parses JSON and logfmt** — Works with both structured formats out of the box.
4. **Shows only real changes** — Outputs a clean diff of structurally different log lines.

### Example

```
$ semdiff prod-good.log prod-bad.log

--- prod-good.log (source: 14238 lines masked)
+++ prod-bad.log (target: 14241 lines masked)

  14236 structurally identical lines hidden

── Removed (2 lines) ──
- L8012: {"level":"info","msg":"Health check passed","service":"api"}
- L8013: {"level":"info","msg":"Metrics flushed","service":"api"}

── Added (5 lines) ──
+ L8010: {"level":"error","msg":"OOM: memory allocation failed","service":"api"}
+ L8011: {"level":"error","msg":"Panic in worker thread 4","service":"api"}
+ L8012: {"level":"warn","msg":"Connection pool exhausted","service":"api"}
+ L8100: {"level":"error","msg":"Shutting down due to fatal error","service":"api"}
+ L8101: {"level":"info","msg":"Graceful shutdown complete","service":"api"}
```

## Anomaly Extraction (Killer Feature)

The `anomalies` subcommand takes a known-good baseline and finds every log entry in the target that has **no structural equivalent** in the baseline — the exact entries you need to investigate during an incident.

```bash
semdiff anomalies -b stable-deploy.log failing-deploy.log
```

```
Anomaly Extraction Report
  Baseline: stable-deploy.log (14238 lines)
  Target:   failing-deploy.log (14241 lines)

⚠ 3 anomalous entries found in target:

  [L8010] {"level":"error","msg":"OOM: memory allocation failed",...}
  [L8011] {"level":"error","msg":"Panic in worker thread 4",...}
  [L8100] {"level":"error","msg":"Shutting down due to fatal error",...}
```

## Auto-Masked Fields

SemDiff automatically detects and masks these dynamic patterns without any configuration:

| Pattern | Example | Masked As |
|---------|---------|-----------|
| ISO-8601 timestamps | `2024-01-15T10:30:00.123Z` | `<TIMESTAMP>` |
| Unix timestamps | `1705312200` | `<UNIX_TS>` |
| UUIDs | `550e8400-e29b-41d4-a716-446655440000` | `<UUID>` |
| IPv4 addresses | `192.168.1.100` | `<IPV4>` |
| IPv6 addresses | `::1`, `fe80::1` | `<IPV6>` |
| Hex pointers | `0x7fff5fbff8a0` | `<HEX_PTR>` |
| Long hex strings | `deadbeef01234567` | `<HEX>` |

Additionally, these common key names are masked entirely: `timestamp`, `ts`, `time`, `request_id`, `trace_id`, `span_id`, `correlation_id`, `duration`, `elapsed`, `latency`, `pid`, `tid`, `hostname`, `session_id`, `token`, and more.

## Options

```
semdiff [OPTIONS] <SOURCE> <TARGET>
semdiff anomalies [OPTIONS] -b <BASELINE> <TARGET>

Options:
    --show-masked        Show the masked (normalized) lines instead of originals
    --no-color           Disable colored output
    --no-line-numbers    Hide line numbers
    -h, --help           Print help
    -V, --version        Print version
```

Use `-` as a filename to read from stdin.

## Exit Codes

| Code | Meaning |
|------|---------|
| `0` | No differences / no anomalies found |
| `1` | Differences or anomalies were found |

This makes SemDiff usable in CI pipelines:

```bash
semdiff anomalies -b baseline.log canary.log || echo "New log patterns detected!"
```

## Supported Formats

- **JSON** — One JSON object per line (JSONL/NDJSON)
- **logfmt** — `key=value key2="quoted value"` pairs
- **Plain text** — Falls back to regex-based masking on raw strings

## Performance

SemDiff processes logs line-by-line with streaming I/O using xxHash for fast non-cryptographic hashing. The release binary is compiled with LTO and stripped for minimal size.

## License

MIT
