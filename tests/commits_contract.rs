mod support;

use lupa::git::GitProvider;
use support::{commit_all, init_git, TempRepo};

#[test]
fn list_commits_returns_required_fields_in_order() {
    let repo = TempRepo::new();
    init_git(&repo.path);
    repo.write("README.md", "one\n");
    commit_all(&repo.path, "first");
    repo.write("README.md", "two\n");
    commit_all(&repo.path, "second");

    let git = GitProvider::new(&repo.path).unwrap();
    let commits = git.list_commits().unwrap();

    assert_eq!(commits.len(), 2);
    assert_eq!(commits[0].subject, "second");
    assert_eq!(commits[1].subject, "first");
    assert_eq!(commits[0].short_hash.len(), 7);
    assert_eq!(commits[0].hash.len(), 40);
    assert!(commits[0].hash.starts_with(&commits[0].short_hash));
    assert!(!commits[0].author_name.is_empty());
    assert!(!commits[0].author_email.is_empty());
    assert!(!commits[0].date.is_empty());
    // orden: más reciente primero
    assert_ne!(commits[0].hash, commits[1].hash);
}
