mod support;

use lupa::git::GitProvider;
use lupa::radar::build_card;
use support::{commit_all, init_git, TempRepo};

#[test]
fn secret_in_readme_command_is_redacted_in_card() {
    let repo = TempRepo::new();
    init_git(&repo.path);
    repo.write(
        "Cargo.toml",
        "[package]\nname = \"tmp\"\nversion = \"0.1.0\"\n",
    );
    repo.write("README.md", "# tmp\n\ncargo run -- --api-key sk-test-123\n");
    commit_all(&repo.path, "init");

    let git = GitProvider::new(&repo.path).unwrap();
    let card = build_card(&repo.path, &git).unwrap();
    let run = card
        .facts
        .start_commands
        .iter()
        .find(|claim| claim.text.contains("cargo run"))
        .unwrap();

    assert!(!run.text.contains("sk-test-123"));
    assert!(run.text.contains("[REDACTED]"));
    assert!(run.evidence.iter().any(|e| e.path == "README.md"));
}
