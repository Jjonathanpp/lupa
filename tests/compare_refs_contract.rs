mod support;

use lupa::errors::LupaError;
use lupa::git::GitProvider;
use support::{commit_all, init_git, TempRepo};

#[test]
fn compare_refs_rejects_invalid_ref_and_lists_changed_files() {
    let repo = TempRepo::new();
    init_git(&repo.path);
    repo.write("a.txt", "one\n");
    commit_all(&repo.path, "first");
    support::git(&repo.path, &["branch", "base"]);
    repo.write("a.txt", "two\n");
    repo.write("b.txt", "new\n");
    commit_all(&repo.path, "second");

    let git = GitProvider::new(&repo.path).unwrap();
    let err = git.compare_refs("bad ref;rm", "HEAD").unwrap_err();
    match err {
        LupaError::InvalidRepo(_) => {}
        other => panic!("esperaba InvalidRepo, got {other:?}"),
    }

    let files = git.compare_refs("base", "HEAD").unwrap();
    assert!(files.iter().any(|f| f == "a.txt"));
    assert!(files.iter().any(|f| f == "b.txt"));
}
