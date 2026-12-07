mod support;

use lupa::git::GitProvider;
use support::{init_git, TempRepo};

#[test]
fn list_commits_redacts_secret_like_subject_and_author() {
    let repo = TempRepo::new();
    init_git(&repo.path);
    repo.write("README.md", "one\n");
    support::git(&repo.path, &["add", "."]);
    let msg = "add api_key=sk-test-123";
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(&repo.path)
        .args(["commit", "-m", msg])
        .env("GIT_AUTHOR_NAME", "Alice token=secretvalue")
        .env("GIT_AUTHOR_EMAIL", "alice+password=hunter2@example.com")
        .env("GIT_COMMITTER_NAME", "Alice token=secretvalue")
        .env("GIT_COMMITTER_EMAIL", "alice+password=hunter2@example.com")
        .output()
        .unwrap();
    assert!(out.status.success(), "commit failed");

    let git = GitProvider::new(&repo.path).unwrap();
    let commits = git.list_commits().unwrap();
    assert_eq!(commits.len(), 1);
    assert!(
        !commits[0].subject.contains("sk-test-123"),
        "subject leaked: {}",
        commits[0].subject
    );
    assert!(
        !commits[0].author_name.contains("secretvalue"),
        "name leaked: {}",
        commits[0].author_name
    );
    assert!(
        !commits[0].author_email.contains("hunter2"),
        "email leaked: {}",
        commits[0].author_email
    );
    assert!(commits[0].subject.contains("[REDACTED]"));
}
