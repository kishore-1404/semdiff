mod masker;
mod parser;
mod differ;
mod output;

use clap::{Parser, Subcommand};
use masker::EntropyMasker;
use output::OutputConfig;
use std::fs::File;
use std::io::{self, Read};
use std::process;

#[derive(Parser)]
#[command(
    name = "semdiff",
    version,
    about = "Semantically compare structured logs by automatically masking dynamic fields.",
    long_about = "SemDiff automatically detects and masks dynamic fields (timestamps, UUIDs, IPs, \
        hex pointers) in JSON and logfmt logs, then produces a clean semantic diff showing only \
        the real structural differences.\n\n\
        Examples:\n  \
        semdiff good.log bad.log              Compare two log files\n  \
        semdiff anomalies -b good.log bad.log Find entries unique to bad.log\n  \
        cat bad.log | semdiff good.log -      Read from stdin",
    after_help = "Use '-' as a filename to read from stdin."
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    /// Source log file (the \"good\" or baseline file). Use '-' for stdin.
    #[arg(value_name = "SOURCE")]
    source: Option<String>,

    /// Target log file (the \"bad\" or comparison file). Use '-' for stdin.
    #[arg(value_name = "TARGET")]
    target: Option<String>,

    /// Show masked lines instead of originals
    #[arg(long, global = true)]
    show_masked: bool,

    /// Disable colored output
    #[arg(long, global = true)]
    no_color: bool,

    /// Hide line numbers
    #[arg(long, global = true)]
    no_line_numbers: bool,
}

#[derive(Subcommand)]
enum Commands {
    /// Extract anomalies: find target entries with no structural match in the baseline
    Anomalies {
        /// Baseline log file (the known-good file). Use '-' for stdin.
        #[arg(short, long, value_name = "FILE")]
        baseline: String,

        /// Target log file to check for anomalies. Use '-' for stdin.
        #[arg(value_name = "TARGET")]
        target: String,

        /// Show masked lines instead of originals
        #[arg(long)]
        show_masked: bool,

        /// Disable colored output
        #[arg(long)]
        no_color: bool,

        /// Hide line numbers
        #[arg(long)]
        no_line_numbers: bool,
    },
}

fn open_input(path: &str) -> Box<dyn Read> {
    if path == "-" {
        Box::new(io::stdin())
    } else {
        match File::open(path) {
            Ok(f) => Box::new(f),
            Err(e) => {
                eprintln!("semdiff: error opening '{}': {}", path, e);
                process::exit(1);
            }
        }
    }
}

fn main() {
    let cli = Cli::parse();
    let masker = EntropyMasker::new();

    match cli.command {
        Some(Commands::Anomalies {
            baseline,
            target,
            show_masked,
            no_color,
            no_line_numbers,
        }) => {
            if baseline == "-" && target == "-" {
                eprintln!("semdiff: cannot read both baseline and target from stdin");
                process::exit(1);
            }

            let config = OutputConfig {
                color: !no_color && output::should_use_color(),
                show_masked,
                show_line_numbers: !no_line_numbers,
            };

            let baseline_reader = open_input(&baseline);
            let target_reader = open_input(&target);
            let result = differ::extract_anomalies(baseline_reader, target_reader, &masker);
            output::print_anomalies(&result, &baseline, &target, &config);

            if !result.anomalies.is_empty() {
                process::exit(1);
            }
        }

        None => {
            // Default: semantic diff mode
            let source = match &cli.source {
                Some(s) => s.clone(),
                None => {
                    eprintln!("semdiff: missing file arguments\n");
                    eprintln!("Usage: semdiff <SOURCE> <TARGET>");
                    eprintln!("       semdiff anomalies -b <BASELINE> <TARGET>");
                    eprintln!("\nRun 'semdiff --help' for more information.");
                    process::exit(1);
                }
            };
            let target = match &cli.target {
                Some(t) => t.clone(),
                None => {
                    eprintln!("semdiff: missing target file argument\n");
                    eprintln!("Usage: semdiff <SOURCE> <TARGET>");
                    process::exit(1);
                }
            };

            if source == "-" && target == "-" {
                eprintln!("semdiff: cannot read both source and target from stdin");
                process::exit(1);
            }

            let config = OutputConfig {
                color: !cli.no_color && output::should_use_color(),
                show_masked: cli.show_masked,
                show_line_numbers: !cli.no_line_numbers,
            };

            let source_reader = open_input(&source);
            let target_reader = open_input(&target);
            let result = differ::semantic_diff(source_reader, target_reader, &masker);
            output::print_diff(&result, &source, &target, &config);

            if !result.only_in_source.is_empty() || !result.only_in_target.is_empty() {
                process::exit(1);
            }
        }
    }
}
