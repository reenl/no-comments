use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

const EXIT_CLEAN: u8 = 0;
const EXIT_FINDINGS: u8 = 1;
const EXIT_ERROR: u8 = 2;

const INSTRUCTION: &str = "\
No workarounds \u{2014} these comments must not exist. Solve them in code: \
type-level guarantee first, runtime check second. If you cannot solve them \
in code, bubble the problem up to the user.";

#[derive(Parser)]
#[command(
    name = "no-comments",
    about = "Zero-tolerance comment linter for Rust, TypeScript and Vue \
              source. The rule: codify invariants instead of commenting \
              them (see no-comments.md)."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    #[command(
        about = "Scan .rs, .ts, .js and .vue files for comments. With no paths, scans the current directory."
    )]
    Check {
        #[arg(help = "Files or directories to scan.")]
        paths: Vec<PathBuf>,
        #[arg(
            long,
            help = "Config file (default: no-comments.toml in the current directory)."
        )]
        config: Option<PathBuf>,
        #[arg(
            long,
            help = "Exit with code 2 when a file failed to parse and was not checked. \
                    Only effective when no comment findings were made."
        )]
        fail_on_parse_error: bool,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let Command::Check {
        paths,
        config,
        fail_on_parse_error,
    } = cli.command;

    let paths: Vec<PathBuf> = if paths.is_empty() {
        vec![PathBuf::from(".")]
    } else {
        paths
    };

    let config_path = config.unwrap_or_else(|| PathBuf::from("no-comments.toml"));
    let config = match no_comments::load_config(&config_path) {
        Ok(c) => c,
        Err(e) => return fail(&e),
    };

    let all = match no_comments::check(&paths, &config) {
        Ok(no_comments::Violations(all)) => all,
        Err(errors) => {
            for no_comments::AnalysisError(e) in &errors {
                eprintln!("error: {e}");
            }
            return ExitCode::from(EXIT_ERROR);
        }
    };

    let total: usize = all.iter().map(|f| f.findings.len()).sum();
    let parse_failures: usize = all.iter().map(|f| f.warnings.len()).sum();
    for file in &all {
        for warning in &file.warnings {
            println!("warning[no-comments]: {}: {warning}", file.path);
        }
        for finding in &file.findings {
            println!("error[no-comments]: {}:{}", file.path, finding.line);
            for text_line in finding.text.lines() {
                println!("  {text_line}");
            }
        }
    }
    if total > 0 {
        println!();
        println!("{INSTRUCTION}");
        println!();
        println!("{total} comment(s) violate the no-comments rule.");
        ExitCode::from(EXIT_FINDINGS)
    } else if fail_on_parse_error && parse_failures > 0 {
        ExitCode::from(EXIT_ERROR)
    } else {
        ExitCode::from(EXIT_CLEAN)
    }
}

fn fail(message: &str) -> ExitCode {
    eprintln!("error: {message}");
    ExitCode::from(EXIT_ERROR)
}
