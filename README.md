<p align="center">
  <img src="https://capsule-render.vercel.app/api?type=waving&height=220&color=0:0f172a,100:334155&text=SemDiff&fontColor=ffffff&fontSize=56&animation=fadeIn&fontAlignY=38&desc=Semantic%20diff%20for%20production%20logs&descAlignY=58" alt="SemDiff banner" />
</p>

<h1 align="center">SemDiff</h1>
<p align="center"><strong>Semantically compare structured logs by automatically masking dynamic fields.</strong></p>

<p align="center">
  <a href="https://github.com/kishore-1404/semdiff/actions"><img src="https://img.shields.io/github/actions/workflow/status/kishore-1404/semdiff/ci.yml?branch=main&style=for-the-badge" alt="Build Status" /></a>
  <a href="https://github.com/kishore-1404/semdiff/blob/main/LICENSE"><img src="https://img.shields.io/github/license/kishore-1404/semdiff?style=for-the-badge" alt="License" /></a>
  <a href="https://github.com/kishore-1404/semdiff/stargazers"><img src="https://img.shields.io/github/stars/kishore-1404/semdiff?style=for-the-badge" alt="Stars" /></a>
  <a href="https://github.com/kishore-1404/semdiff/network/members"><img src="https://img.shields.io/github/forks/kishore-1404/semdiff?style=for-the-badge" alt="Forks" /></a>
  <a href="https://github.com/kishore-1404/semdiff/issues"><img src="https://img.shields.io/github/issues/kishore-1404/semdiff?style=for-the-badge" alt="Issues" /></a>
  <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/Built%20with-Rust-000000?style=for-the-badge&logo=rust" alt="Rust" /></a>
</p>

<p align="center">
  <img src="https://readme-typing-svg.demolab.com?font=Fira+Code&weight=600&size=18&duration=3000&pause=900&color=38BDF8&center=true&vCenter=true&width=780&lines=Stop+diffing+noise.+Compare+log+structure.;Auto-mask+timestamps%2C+UUIDs%2C+IPs%2C+trace+IDs.;Find+real+regressions+in+seconds." alt="Typing animation" />
</p>

---

## Overview

Traditional `diff` fails on real production logs because every line contains changing values (timestamps, UUIDs, IPs, trace IDs).  
**SemDiff** strips that noise automatically and surfaces only meaningful structural changes — with zero config.

## Features

- Automatic masking of dynamic fields (timestamps, UUIDs, IPs, hex values, IDs, and more)
- Structural diff for logs with high signal and low noise
- Built-in support for **JSON**, **logfmt**, and plain text fallback
- Key-order normalization for JSON to avoid false positives
- `anomalies` mode to extract entries with no baseline match
- CI-friendly exit codes for automation and gating

## Demo / Preview

```bash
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

### Anomaly Extraction

```bash
semdiff anomalies -b stable-deploy.log failing-deploy.log
```

```text
Anomaly Extraction Report
  Baseline: stable-deploy.log (14238 lines)
  Target:   failing-deploy.log (14241 lines)

⚠ 3 anomalous entries found in target:

  [L8010] {"level":"error","msg":"OOM: memory allocation failed",...}
  [L8011] {"level":"error","msg":"Panic in worker thread 4",...}
  [L8100] {"level":"error","msg":"Shutting down due to fatal error",...}
```

## Tech Stack

<p>
  <img src="https://img.shields.io/badge/Rust-95.4%25-000000?style=flat-square&logo=rust" alt="Rust" />
  <img src="https://img.shields.io/badge/Ruby-4.6%25-CC342D?style=flat-square&logo=ruby" alt="Ruby" />
  <img src="https://img.shields.io/badge/CLI-Tool-1f2937?style=flat-square&logo=gnu-bash" alt="CLI Tool" />
</p>

## Installation

### Prerequisites

- [Rust toolchain (rustup)](https://rustup.rs)
- Git

### Build from source

```bash
git clone https://github.com/kishore-1404/semdiff.git
cd semdiff
cargo build --release
```

Run help:

```bash
./target/release/semdiff --help
```

Windows PowerShell:

```powershell
.\target\release\semdiff.exe --help
```

You can also run without installing:

```bash
cargo run --release -- --help
```

## Usage

### Quick start

```bash
# Compare two log files
semdiff good.log bad.log

# Find anomalies in target compared to baseline
semdiff anomalies -b good.log bad.log

# Read from stdin
kubectl logs deploy/api-v2 | semdiff baseline.log -
```

### CLI options

```text
semdiff [OPTIONS] <SOURCE> <TARGET>
semdiff anomalies [OPTIONS] -b <BASELINE> <TARGET>

Options:
    --show-masked        Show masked/normalized lines
    --no-color           Disable colored output
    --no-line-numbers    Hide line numbers
    -h, --help           Print help
    -V, --version        Print version
```

Use `-` as a filename to read from stdin.

### Exit codes

| Code | Meaning |
|------|---------|
| `0`  | No differences / no anomalies found |
| `1`  | Differences or anomalies found |

CI example:

```bash
semdiff anomalies -b baseline.log canary.log || echo "New log patterns detected!"
```

## Auto-Masked Fields

| Pattern | Example | Masked As |
|---------|---------|-----------|
| ISO-8601 timestamps | `2024-01-15T10:30:00.123Z` | `<TIMESTAMP>` |
| Unix timestamps | `1705312200` | `<UNIX_TS>` |
| UUIDs | `550e8400-e29b-41d4-a716-446655440000` | `<UUID>` |
| IPv4 addresses | `192.168.1.100` | `<IPV4>` |
| IPv6 addresses | `::1`, `fe80::1` | `<IPV6>` |
| Hex pointers | `0x7fff5fbff8a0` | `<HEX_PTR>` |
| Long hex strings | `deadbeef01234567` | `<HEX>` |

Also masks common dynamic keys such as: `timestamp`, `ts`, `time`, `request_id`, `trace_id`, `span_id`, `correlation_id`, `duration`, `elapsed`, `latency`, `pid`, `tid`, `hostname`, `session_id`, `token`, and more.

## Supported Formats

- JSON (JSONL / NDJSON)
- logfmt (`key=value`)
- Plain text (regex-based masking fallback)

## Project Structure

```text
semdiff/
├── src/              # Core CLI + diff/masking logic
├── release/          # Optional prebuilt artifacts
├── Cargo.toml        # Rust crate configuration
└── README.md
```

## Roadmap

- [ ] Configurable custom masking patterns
- [ ] Ignore/include key filters
- [ ] Streaming diff for very large files
- [ ] Machine-readable output format (JSON)

## Contributing

Contributions are welcome.  
Open an issue for discussion, then submit a PR with clear context and tests where applicable.

## GitHub Insights

<p align="center">
  <img height="165" src="https://github-readme-stats.vercel.app/api?username=kishore-1404&show_icons=true&theme=transparent&hide_border=true" alt="GitHub stats" />
  <img height="165" src="https://github-readme-stats.vercel.app/api/top-langs/?username=kishore-1404&layout=compact&theme=transparent&hide_border=true" alt="Top languages" />
</p>

## License

This project is licensed under the MIT License. See [LICENSE](https://github.com/kishore-1404/semdiff/blob/main/LICENSE).
