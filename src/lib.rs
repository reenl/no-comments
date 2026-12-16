use std::path::{Path, PathBuf};

use ra_ap_rustc_lexer::{FrontmatterAllowed, TokenKind, tokenize};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub line: usize,
    pub text: String,
}

pub fn scan_source(source: &str) -> Vec<Finding> {
    let mut offset = 0usize;
    let mut line = 1usize;
    let mut findings = Vec::new();

    for token in tokenize(source, FrontmatterAllowed::No) {
        let end = offset + token.len as usize;
        let text = &source[offset..end];
        if matches!(
            token.kind,
            TokenKind::LineComment { .. } | TokenKind::BlockComment { .. }
        ) {
            findings.push(Finding {
                line,
                text: text.to_string(),
            });
        }
        line += text.matches('\n').count();
        offset = end;
    }

    findings
}

#[derive(Debug, Clone)]
pub struct FileFindings {
    pub path: String,
    pub findings: Vec<Finding>,
}

#[derive(Debug, Clone)]
pub struct Violations(pub Vec<FileFindings>);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnalysisError(pub String);

#[derive(serde::Deserialize, Debug, Default)]
#[serde(deny_unknown_fields, default)]
pub struct Config {
    #[serde(default)]
    pub exclude: Vec<String>,
}

pub fn load_config(path: &Path) -> Result<Config, String> {
    if !path.exists() {
        return Ok(Config::default());
    }
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read config {}: {e}", path.display()))?;
    toml::from_str(&text).map_err(|e| format!("invalid config {}: {e}", path.display()))
}

pub fn check(paths: &[PathBuf], config: &Config) -> Result<Violations, Vec<AnalysisError>> {
    let mut all: Vec<FileFindings> = Vec::new();
    let mut errors: Vec<AnalysisError> = Vec::new();

    for root in paths {
        scan_root(root, &config.exclude, &mut all, &mut errors);
    }

    if !errors.is_empty() {
        return Err(errors);
    }
    Ok(Violations(all))
}

fn scan_root(
    root: &Path,
    exclude: &[String],
    all: &mut Vec<FileFindings>,
    errors: &mut Vec<AnalysisError>,
) {
    let matcher = match build_matcher(root, exclude) {
        Ok(m) => m,
        Err(e) => {
            errors.push(AnalysisError(e));
            return;
        }
    };

    if root.is_file() {
        scan_file(root, root, all, errors);
        return;
    }

    let walker = ignore::WalkBuilder::new(root)
        .standard_filters(true)
        .build();

    for entry in walker {
        let entry = match entry {
            Ok(e) => e,
            Err(e) => {
                errors.push(AnalysisError(format!("walk error: {e}")));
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
        scan_file(root, path, all, errors);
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
    all: &mut Vec<FileFindings>,
    errors: &mut Vec<AnalysisError>,
) {
    let source = match std::fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            errors.push(AnalysisError(format!(
                "cannot read {}: {e}",
                path.display()
            )));
            return;
        }
    };
    let findings = scan_source(&source);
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
