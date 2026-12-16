use std::path::{Path, PathBuf};
use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_no-comments")
}

fn run(cwd: &Path, args: &[&str]) -> (i32, String, String) {
    let out = Command::new(bin())
        .args(args)
        .current_dir(cwd)
        .output()
        .expect("failed to run binary");
    (
        out.status.code().unwrap(),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

#[test]
fn clean_directory_exits_zero() {
    let (code, stdout, _) = run(&fixture("clean"), &["check"]);
    assert_eq!(code, 0, "stdout: {stdout}");
    assert!(stdout.trim().is_empty());
}

#[test]
fn dirty_file_exits_one_with_diagnostic() {
    let (code, stdout, _) = run(&fixture("dirty"), &["check"]);
    assert_eq!(code, 1);
    assert!(stdout.contains("error[no-comments]: dirty.rs:2"));
    assert!(stdout.contains("  // callers hold the workspace lock"));
    assert!(stdout.contains("No workarounds"));
    assert!(stdout.contains("bubble the problem up to the user"));
    assert!(stdout.contains("1 comment(s) violate the no-comments rule."));
}

#[test]
fn excludes_are_respected() {
    let (code, stdout, _) = run(&fixture("excluded"), &["check"]);
    assert_eq!(code, 0, "stdout: {stdout}");
}

#[test]
fn invalid_utf8_exits_two() {
    let (code, _, stderr) = run(&fixture("invalid-utf8"), &["check"]);
    assert_eq!(code, 2);
    assert!(stderr.contains("cannot read"));
}

#[test]
fn invalid_toml_config_exits_two() {
    let (code, _, stderr) = run(&fixture("bad-pattern"), &["check"]);
    assert_eq!(code, 2);
    assert!(stderr.contains("invalid config"));
}

#[test]
fn unknown_config_field_exits_two() {
    let (code, _, stderr) = run(
        &fixture("bad-config"),
        &["check", "--config", "extra-key.toml"],
    );
    assert_eq!(code, 2);
    assert!(stderr.contains("invalid config"));
}

#[test]
fn explicit_file_path_is_scanned() {
    let (code, stdout, _) = run(&fixture("dirty"), &["check", "dirty.rs"]);
    assert_eq!(code, 1);
    assert!(stdout.contains("error[no-comments]: dirty.rs:2"));
}

#[test]
fn ts_and_vue_clean_directory_exits_zero() {
    let (code, stdout, _) = run(&fixture("ts-clean"), &["check"]);
    assert_eq!(code, 0, "stdout: {stdout}");
    assert!(stdout.trim().is_empty());
}

#[test]
fn ts_comments_are_flagged() {
    let (code, stdout, _) = run(&fixture("ts-dirty"), &["check", "dirty.ts"]);
    assert_eq!(code, 1, "stdout: {stdout}");
    assert!(stdout.contains("error[no-comments]: dirty.ts:2"));
    assert!(stdout.contains("  // callers hold the workspace lock"));
    assert!(stdout.contains("error[no-comments]: dirty.ts:3"));
    assert!(stdout.contains("  /* inline rule */"));
    assert!(stdout.contains("2 comment(s) violate the no-comments rule."));
}

#[test]
fn vue_script_comments_use_original_file_lines() {
    let (code, stdout, _) = run(&fixture("ts-dirty"), &["check", "dirty.vue"]);
    assert_eq!(code, 1, "stdout: {stdout}");
    assert!(stdout.contains("error[no-comments]: dirty.vue:7"));
    assert!(stdout.contains("  // line comment inside the setup block"));
    assert!(stdout.contains("error[no-comments]: dirty.vue:12"));
    assert!(stdout.contains("  /* block comment in a plain js block */"));
}

#[test]
fn html_comments_in_templates_are_never_flagged() {
    let (code, stdout, _) = run(&fixture("ts-dirty"), &["check", "dirty.vue"]);
    assert!(
        !stdout.contains("HTML comment is never flagged"),
        "stdout: {stdout}"
    );
    assert_eq!(code, 1);
    assert!(stdout.contains("2 comment(s) violate the no-comments rule."));
}

#[test]
fn parse_error_warns_but_exits_zero_by_default() {
    let (code, stdout, _) = run(&fixture("ts-parse-error"), &["check"]);
    assert_eq!(code, 0, "stdout: {stdout}");
    assert!(stdout.contains("warning[no-comments]: broken.ts: parse failed, file not checked:"));
}

#[test]
fn fail_on_parse_error_exits_two_without_findings() {
    let (code, stdout, _) = run(
        &fixture("ts-parse-error"),
        &["check", "--fail-on-parse-error"],
    );
    assert_eq!(code, 2, "stdout: {stdout}");
    assert!(stdout.contains("warning[no-comments]: broken.ts: parse failed, file not checked:"));
}

#[test]
fn findings_outrank_parse_errors_with_the_flag() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures");
    let (code, stdout, _) = run(
        &fixtures,
        &["check", "ts-dirty/dirty.ts", "ts-parse-error/broken.ts"],
    );
    assert_eq!(code, 1, "stdout: {stdout}");
    assert!(stdout.contains("warning[no-comments]: ts-parse-error/broken.ts: parse failed"));
    assert!(stdout.contains("error[no-comments]: ts-dirty/dirty.ts:2"));
}
