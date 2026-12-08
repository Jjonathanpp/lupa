mod support;
use std::process::Command;
use support::{commit_all, init_git, TempRepo};

#[test]
fn cli_checks_subcommand_lists_deterministic_findings() {
    let repo = TempRepo::new();
    init_git(&repo.path);
    repo.write("README.md", "base\n");
    commit_all(&repo.path, "first");
    support::git(&repo.path, &["branch", "base"]);

    repo.write(
        "Cargo.toml",
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n",
    );
    repo.write(
        "src/lib.rs",
        "pub fn token() -> &'static str {\n    \"token=abcdef\"\n}\n// FIXME: ejemplo\n",
    );
    commit_all(&repo.path, "second");

    let out = Command::new(env!("CARGO_BIN_EXE_lupa"))
        .args(["checks", "--repo"])
        .arg(&repo.path)
        .args(["--from", "base", "--to", "HEAD"])
        .output()
        .expect("run lupa");
    let stdout = String::from_utf8(out.stdout).unwrap();
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert_eq!(out.status.code(), Some(0), "stderr: {stderr}");
    assert!(stdout.contains("secreto"), "stdout: {stdout}");
    assert!(stdout.contains("FIXME"), "stdout: {stdout}");
    assert!(stdout.contains("Cargo.lock"), "stdout: {stdout}");
}
