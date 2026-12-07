mod support;
use std::process::Command;
use support::{commit_all, init_git, TempRepo};

#[test]
fn cli_compare_subcommand_lists_changed_files() {
    let repo = TempRepo::new();
    init_git(&repo.path);
    repo.write("a.txt", "one\n");
    commit_all(&repo.path, "first");
    support::git(&repo.path, &["branch", "base"]);
    repo.write("a.txt", "two\n");
    repo.write("b.txt", "new\n");
    commit_all(&repo.path, "second");

    let out = Command::new(env!("CARGO_BIN_EXE_lupa"))
        .args(["compare", "--repo"])
        .arg(&repo.path)
        .args(["--from", "base", "--to", "HEAD"])
        .output()
        .expect("run lupa");
    let stdout = String::from_utf8(out.stdout).unwrap();
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert_eq!(out.status.code(), Some(0), "stderr: {stderr}");
    assert!(stdout.contains("a.txt"), "stdout: {stdout}");
    assert!(stdout.contains("b.txt"), "stdout: {stdout}");
}
