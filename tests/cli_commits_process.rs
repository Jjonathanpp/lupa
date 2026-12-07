mod support;

use std::process::Command;
use support::{commit_all, init_git, TempRepo};

fn seed() -> TempRepo {
    let repo = TempRepo::new();
    init_git(&repo.path);
    repo.write("README.md", "one\n");
    commit_all(&repo.path, "first");
    repo.write("README.md", "two\n");
    commit_all(&repo.path, "second");
    repo
}

#[test]
fn cli_commits_subcommand_lists_commits_in_order() {
    let repo = seed();
    let out = Command::new(env!("CARGO_BIN_EXE_lupa"))
        .arg("commits")
        .arg("--repo")
        .arg(&repo.path)
        .output()
        .expect("run lupa");
    let stdout = String::from_utf8(out.stdout).unwrap();
    let stderr = String::from_utf8(out.stderr).unwrap();
    assert_eq!(out.status.code(), Some(0), "stderr: {stderr}");
    assert!(stderr.is_empty(), "stderr: {stderr}");
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines.len(), 2);
    assert!(lines[0].contains("second"));
    assert!(lines[1].contains("first"));
    // formato mínimo estable: <short> <subject>
    let first = lines[0].splitn(2, ' ').collect::<Vec<_>>();
    assert_eq!(first[0].len(), 7);
}
