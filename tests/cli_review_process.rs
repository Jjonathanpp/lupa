mod support;
use std::process::Command;
use support::{commit_all, init_git, TempRepo};

#[test]
fn cli_review_subcommand_prints_deterministic_findings_without_ai() {
    let repo = TempRepo::new();
    init_git(&repo.path);
    repo.write("README.md", "base\n");
    commit_all(&repo.path, "first");
    support::git(&repo.path, &["branch", "base"]);

    repo.write(
        "src/app.rs",
        "fn main() {\n    // TODO: borrar\n    println!(\"hola\");\n}\n",
    );
    commit_all(&repo.path, "second");

    let out = Command::new(env!("CARGO_BIN_EXE_lupa"))
        .args(["review", "--repo"])
        .arg(&repo.path)
        .args(["--from", "base", "--to", "HEAD"])
        .output()
        .expect("run lupa");
    let stdout = String::from_utf8(out.stdout).unwrap();
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert_eq!(out.status.code(), Some(0), "stderr: {stderr}");
    assert!(stdout.contains("TODO"), "stdout: {stdout}");
    assert!(
        stdout.contains("revisi\u{f3}n IA omitida"),
        "stdout: {stdout}"
    );
    assert!(!stdout.contains("no lo s\u{e9}"), "stdout: {stdout}");
}
