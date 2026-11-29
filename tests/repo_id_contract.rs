mod support;

use support::{commit_all, init_git, TempRepo};

#[test]
fn repo_id_is_canonical_path_with_forward_slashes() {
    let repo = TempRepo::new();
    init_git(&repo.path);
    repo.write(
        "Cargo.toml",
        "[package]\nname = \"tmp\"\nversion = \"0.1.0\"\n",
    );
    commit_all(&repo.path, "init");
    std::fs::create_dir_all(repo.path.join("sub")).unwrap();

    let git = lupa::git::GitProvider::new(&repo.path).unwrap();
    let weird = repo.path.join("sub").join("..");
    let card = lupa::radar::build_card(&weird, &git).unwrap();

    let expected = repo
        .path
        .canonicalize()
        .unwrap()
        .to_string_lossy()
        .trim_start_matches("\\\\?\\")
        .replace('\\', "/");
    assert_eq!(card.repo_id, expected);
    assert!(!card.repo_id.contains(".."));
}
