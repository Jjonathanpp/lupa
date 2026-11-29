mod support;

use lupa::errors::LupaError;
use support::TempRepo;

#[test]
fn is_safe_rejects_missing_file_because_existence_cannot_be_proven() {
    let repo = TempRepo::new();
    assert!(!lupa::evidence::is_safe(&repo.path, "missing.txt"));
}

#[test]
fn read_text_reports_missing_file_as_invalid_repo() {
    let repo = TempRepo::new();
    let result = lupa::evidence::read_text(&repo.path, "missing.txt");
    assert!(matches!(result, Err(LupaError::InvalidRepo(_))));
}

#[test]
fn is_safe_rejects_repo_that_cannot_be_canonicalized() {
    let missing = std::env::temp_dir().join(format!(
        "lupa-no-existe-{}-{}",
        std::process::id(),
        std::process::id()
    ));
    assert!(!lupa::evidence::is_safe(&missing, "README.md"));
}
