mod support;

use support::{commit_all, init_git, TempRepo};

#[test]
fn git_provider_new_accepts_directory_inside_worktree() {
    let repo = TempRepo::new();
    init_git(&repo.path);
    repo.write("README.md", "x\n");
    commit_all(&repo.path, "init");
    let sub = repo.path.join("src/nested");
    std::fs::create_dir_all(&sub).unwrap();

    let git = lupa::git::GitProvider::new(&sub).expect("subdirectorio debe ser repo válido");
    let facts = git.facts().unwrap();
    assert!(!facts.branch.is_empty());
    assert_eq!(facts.head_full.len(), 40);
    assert_eq!(facts.head, facts.head_full[..7]);
}
