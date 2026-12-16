use std::path::{Path, PathBuf};

use oxc_allocator::Allocator;
use oxc_parser::Parser;
use oxc_span::SourceType;
use ra_ap_rustc_lexer::{FrontmatterAllowed, TokenKind, tokenize};

pub const SCANNED_EXTENSIONS: [&str; 8] = ["rs", "ts", "mts", "cts", "js", "mjs", "cjs", "vue"];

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
    pub warnings: Vec<String>,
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
        if !is_scanned(path) {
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

fn is_scanned(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| SCANNED_EXTENSIONS.contains(&e))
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
    let (findings, warnings) = match path.extension().and_then(|e| e.to_str()) {
        Some("rs") => (scan_source(&source), Vec::new()),
        Some("ts") | Some("mts") | Some("cts") => scan_ts(&source, true),
        Some("js") | Some("mjs") | Some("cjs") => scan_ts(&source, false),
        Some("vue") => scan_vue(&source),
        _ => (Vec::new(), Vec::new()),
    };
    if findings.is_empty() && warnings.is_empty() {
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
        warnings,
    });
}

fn scan_ts(source: &str, typescript: bool) -> (Vec<Finding>, Vec<String>) {
    let allocator = Allocator::default();
    let source_type = SourceType::default()
        .with_typescript(typescript)
        .with_module(true);
    let ret = Parser::new(&allocator, source, source_type).parse();
    if !ret.diagnostics.is_empty() {
        let msg = ret
            .diagnostics
            .iter()
            .next()
            .map(|d| d.to_string())
            .unwrap_or_else(|| "unknown parse error".to_string());
        return (
            Vec::new(),
            vec![format!("parse failed, file not checked: {msg}")],
        );
    }
    let mut findings: Vec<Finding> = ret
        .program
        .comments
        .iter()
        .map(|comment| {
            let start = comment.span.start as usize;
            let end = comment.span.end as usize;
            Finding {
                line: 1 + source[..start].matches('\n').count(),
                text: source[start..end].to_string(),
            }
        })
        .collect();
    findings.sort_by_key(|f| f.line);
    (findings, Vec::new())
}

fn scan_vue(source: &str) -> (Vec<Finding>, Vec<String>) {
    let mut findings = Vec::new();
    let mut warnings = Vec::new();
    let lower = source.to_ascii_lowercase();
    let mut pos = 0usize;

    while let Some(rel) = lower[pos..].find("<script") {
        let tag_start = pos + rel;
        let after_name = tag_start + "<script".len();
        if !source[after_name..].starts_with([' ', '\t', '\n', '\r', '/', '>']) {
            pos = after_name;
            continue;
        }
        let Some(tag_end_rel) = find_tag_end(source, after_name) else {
            break;
        };
        let open_tag = &source[tag_start..tag_end_rel];
        let content_start = if open_tag.trim_end().ends_with('/') {
            tag_end_rel
        } else {
            tag_end_rel + 1
        };
        let lang = parse_lang_attribute(open_tag);
        let typescript = lang.is_none_or(|l| l.eq_ignore_ascii_case("ts"));

        let content_end = lower[content_start..]
            .find("</script")
            .map(|r| content_start + r)
            .unwrap_or(source.len());
        let content = &source[content_start..content_end];

        let (mut block_findings, mut block_warnings) = scan_ts(content, typescript);
        let line_offset = source[..content_start].matches('\n').count();
        for finding in &mut block_findings {
            finding.line += line_offset;
        }
        findings.append(&mut block_findings);
        warnings.append(&mut block_warnings);

        pos = content_end;
    }

    findings.sort_by_key(|f| f.line);
    (findings, warnings)
}

fn find_tag_end(source: &str, from: usize) -> Option<usize> {
    let bytes = source.as_bytes();
    let mut quote = None;
    let mut i = from;
    while i < bytes.len() {
        let c = bytes[i];
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => {}
            None => match c {
                b'"' | b'\'' => quote = Some(c),
                b'>' => return Some(i),
                _ => {}
            },
        }
        i += 1;
    }
    None
}

fn parse_lang_attribute(open_tag: &str) -> Option<&str> {
    let bytes = open_tag.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if (i == 0 || bytes[i - 1].is_ascii_whitespace() || bytes[i - 1] == b'<')
            && open_tag[i..]
                .get(..4)
                .is_some_and(|s| s.eq_ignore_ascii_case("lang"))
        {
            let mut j = i + 4;
            while j < bytes.len() && (bytes[j] as char).is_whitespace() {
                j += 1;
            }
            if j < bytes.len() && bytes[j] == b'=' {
                j += 1;
                while j < bytes.len() && (bytes[j] as char).is_whitespace() {
                    j += 1;
                }
                if j < bytes.len() && (bytes[j] == b'"' || bytes[j] == b'\'') {
                    let quote = bytes[j];
                    let value_start = j + 1;
                    if let Some(close) = open_tag[value_start..].find(quote as char) {
                        return Some(&open_tag[value_start..value_start + close]);
                    }
                } else {
                    let value_start = j;
                    let value_end = open_tag[value_start..]
                        .find(char::is_whitespace)
                        .map(|r| value_start + r)
                        .unwrap_or(open_tag.len());
                    return Some(&open_tag[value_start..value_end]);
                }
            }
        }
        i += 1;
    }
    None
}
