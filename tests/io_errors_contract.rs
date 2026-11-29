mod support;

use lupa::domain::{GitFacts, ManifestInfo, RepoFacts};
use lupa::evidence::read_text;
use lupa::facts::FactExtractor;
use lupa::fingerprint::compute_fingerprint;
use std::path::PathBuf;
use support::TempRepo;

fn missing_repo() -> PathBuf {
    std::env::temp_dir().join(format!("lupa-io-missing-{}", std::process::id()))
}

#[test]
fn fact_extraction_propagates_an_unreadable_root() {
    let repo = missing_repo();
    let _ = std::fs::remove_dir_all(&repo);

    let result = FactExtractor::new(&repo).extract(&GitFacts::default());

    assert!(
        result.is_err(),
        "un repo ilegible no debe producir una ficha vacia"
    );
}

#[test]
fn fingerprint_propagates_an_unreadable_root() {
    let repo = missing_repo();
    let _ = std::fs::remove_dir_all(&repo);

    let result = compute_fingerprint(&repo, &RepoFacts::default(), "abc", false);

    assert!(
        result.is_err(),
        "la huella no debe calcularse sin poder leer la raiz"
    );
}

#[test]
fn fingerprint_propagates_a_spec_path_that_cannot_be_read() {
    let repo = TempRepo::new();
    std::fs::create_dir(repo.path.join("Cargo.toml")).unwrap();
    let facts = RepoFacts {
        manifests: vec![ManifestInfo {
            path: "Cargo.toml".to_string(),
            kind: "manifest".to_string(),
            line: 1,
        }],
        ..Default::default()
    };

    let result = compute_fingerprint(&repo.path, &facts, "abc", false);

    assert!(
        result.is_err(),
        "un manifest citado ilegible no debe omitirse"
    );
}

#[test]
fn unsafe_path_errors_do_not_echo_repo_names() {
    let repo = TempRepo::new();

    let error = read_text(&repo.path, "../sk-test-secret.txt").unwrap_err();

    assert!(
        !format!("{error}").contains("sk-test-secret"),
        "el mensaje filtra la ruta: {error}"
    );
}
