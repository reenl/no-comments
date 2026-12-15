use std::path::{Path, PathBuf};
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
    about = "Zero-tolerance comment linter for Rust source. \
              The rule: codify invariants instead of commenting them \
              (see no-comments.md)."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    #[command(about = "Scan .rs files for comments. With no paths, scans the current directory.")]
    Check {
        #[arg(help = "Files or directories to scan.")]
        paths: Vec<PathBuf>,
        #[arg(
            long,
            help = "Config file (default: no-comments.toml in the current directory)."
        )]
        config: Option<PathBuf>,
    },
}

struct FileFindings {
    path: String,
    findings: Vec<no_comments::Finding>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let Command::Check { paths, config } = cli.command;

    let paths: Vec<PathBuf> = if paths.is_empty() {
        vec![PathBuf::from(".")]
    } else {
        paths
    };

    let config_path = config.unwrap_or_else(|| PathBuf::from("no-comments.toml"));
    let config = match load_config(&config_path) {
        Ok(c) => c,
        Err(e) => return fail(&e),
    };

    let mut all: Vec<FileFindings> = Vec::new();
    let mut errors: Vec<String> = Vec::new();

    for root in &paths {
        scan_root(root, &config.exclude, &mut all, &mut errors);
    }

    for e in &errors {
        eprintln!("error: {e}");
    }
    if !errors.is_empty() {
        return ExitCode::from(EXIT_ERROR);
    }

    let total: usize = all.iter().map(|f| f.findings.len()).sum();
    for file in &all {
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
    } else {
        ExitCode::from(EXIT_CLEAN)
    }
}

fn fail(message: &str) -> ExitCode {
    eprintln!("error: {message}");
    ExitCode::from(EXIT_ERROR)
}

#[derive(serde::Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct Config {
    #[serde(default)]
    exclude: Vec<String>,
}

fn load_config(path: &Path) -> Result<Config, String> {
    if !path.exists() {
        return Ok(Config::default());
    }
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read config {}: {e}", path.display()))?;
    toml::from_str(&text).map_err(|e| format!("invalid config {}: {e}", path.display()))
}

fn scan_root(
    root: &Path,
    exclude: &[String],
    all: &mut Vec<FileFindings>,
    errors: &mut Vec<String>,
) {
    let matcher = match build_matcher(root, exclude) {
        Ok(m) => m,
        Err(e) => {
            errors.push(e);
            return;
        }
    };

    if root.is_file() {
        scan_file(root, root, &matcher, all, errors);
        return;
    }

    let walker = ignore::WalkBuilder::new(root)
        .standard_filters(true)
        .build();

    for entry in walker {
        let entry = match entry {
            Ok(e) => e,
            Err(e) => {
                errors.push(format!("walk error: {e}"));
                continue;
            }
        };
        if !entry.file_type().is_some_and(|t| t.is_file()) {
            continue;
        }
        let path = entry.path();
        if path.extension().is_none_or(|e| e != "rs") {
            continue;
        }
        let rel = path.strip_prefix(root).unwrap_or(path);
        if matcher
            .matched(rel, entry.file_type().is_some_and(|t| t.is_dir()))
            .is_ignore()
        {
            continue;
        }
        scan_file(root, path, &matcher, all, errors);
    }
}

fn build_matcher(root: &Path, exclude: &[String]) -> Result<ignore::gitignore::Gitignore, String> {
    let mut builder = ignore::gitignore::GitignoreBuilder::new(root);
    for pattern in exclude {
        builder
            .add_line(None, pattern)
            .map_err(|e| format!("invalid exclude pattern {pattern:?}: {e}"))?;
    }
    builder
        .build()
        .map_err(|e| format!("invalid exclude patterns: {e}"))
}

fn scan_file(
    root: &Path,
    path: &Path,
    _matcher: &ignore::gitignore::Gitignore,
    all: &mut Vec<FileFindings>,
    errors: &mut Vec<String>,
) {
    let source = match std::fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            errors.push(format!("cannot read {}: {e}", path.display()));
            return;
        }
    };
    let findings = no_comments::scan_source(&source);
    if findings.is_empty() {
        return;
    }
    let rel = path.strip_prefix(root).unwrap_or(path);
    let display = if rel.as_os_str().is_empty() {
        path.display().to_string()
    } else {
        rel.display().to_string()
    };
    all.push(FileFindings {
        path: display,
        findings,
    });
}
