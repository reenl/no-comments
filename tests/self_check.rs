use std::path::Path;
use std::process::Command;

#[test]
fn repo_itself_passes_the_rule() {
    let out = Command::new(env!("CARGO_BIN_EXE_no-comments"))
        .args(["check"])
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")))
        .output()
        .expect("failed to run binary");
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    assert!(
        out.status.success(),
        "no-comments check failed on the repo itself\nstdout: {stdout}\nstderr: {stderr}"
    );
    assert!(stdout.trim().is_empty(), "stdout: {stdout}");
}
