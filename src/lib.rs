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

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(src: &str) -> Vec<usize> {
        scan_source(src).into_iter().map(|f| f.line).collect()
    }

    #[test]
    fn clean_source_has_no_findings() {
        assert!(scan_source("fn main() {\n    let x = 1;\n}\n").is_empty());
    }

    #[test]
    fn line_comments() {
        assert_eq!(lines("// one\nfn f() {}\n// two\n"), vec![1, 3]);
    }

    #[test]
    fn trailing_line_comment() {
        assert_eq!(lines("fn f() {} // hi\n"), vec![1]);
    }

    #[test]
    fn block_comments() {
        assert_eq!(lines("/* a */ fn f() {}\n/* b */\n"), vec![1, 2]);
    }

    #[test]
    fn nested_block_comments_are_one_finding() {
        assert_eq!(
            lines("/* outer /* inner */ still outer */\nfn f() {}\n"),
            vec![1]
        );
    }

    #[test]
    fn unterminated_block_comment_is_a_finding() {
        assert_eq!(lines("/* never closed\nfn f() {}\n"), vec![1]);
    }

    #[test]
    fn doc_comments_are_findings() {
        assert_eq!(lines("//! module\n/// item\nfn f() {}\n"), vec![1, 2]);
    }

    #[test]
    fn doc_block_comments_are_findings() {
        assert_eq!(lines("/** doc */\nfn f() {}\n"), vec![1]);
    }

    #[test]
    fn comment_like_text_in_literals_is_not_a_finding() {
        let src = r##"
fn f() {
    let a = "// not a comment";
    let b = r#"// raw"#;
    let c = 'x';
    let d = "//";
    let e = b"// bytes";
}
"##;
        assert!(scan_source(src).is_empty());
    }

    #[test]
    fn line_numbers_track_multi_line_comments() {
        assert_eq!(lines("/* a\nb */\n// c\n"), vec![1, 3]);
    }
}
