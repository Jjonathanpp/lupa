mod support;

use lupa::domain::{Claim, EvidenceRef, ManifestInfo, RepoFacts};
use lupa::fingerprint::compute_fingerprint;
use support::TempRepo;

fn cited(path: &str) -> Claim {
    Claim {
        text: "x".to_string(),
        evidence: vec![EvidenceRef {
            path: path.to_string(),
            line: Some(1),
        }],
    }
}

#[test]
fn fingerprint_ignores_files_only_cited_by_non_spec_claims() {
    let repo = TempRepo::new();
    repo.write("notes.txt", "uno\n");
    let facts = RepoFacts {
        start_commands: vec![cited("notes.txt")],
        ..Default::default()
    };

    let before = compute_fingerprint(&repo.path, &facts, "abc", false).unwrap();
    repo.write("notes.txt", "dos\n");
    let after = compute_fingerprint(&repo.path, &facts, "abc", false).unwrap();

    assert_eq!(before, after);
}

#[test]
fn fingerprint_ignores_readme_prefixed_decoy_files() {
    let repo = TempRepo::new();
    repo.write("README.md", "uno\n");
    repo.write("README.cache", "cache\n");

    let before = compute_fingerprint(&repo.path, &RepoFacts::default(), "abc", false).unwrap();
    repo.write("README.cache", "cambio\n");
    let after = compute_fingerprint(&repo.path, &RepoFacts::default(), "abc", false).unwrap();

    assert_eq!(before, after);
}

#[test]
fn fingerprint_skips_missing_spec_paths_instead_of_hashing_empty() {
    let repo = TempRepo::new();
    let facts = RepoFacts {
        manifests: vec![ManifestInfo {
            path: "Cargo.toml".to_string(),
            kind: "manifest".to_string(),
            line: 1,
        }],
        ..Default::default()
    };

    let with_missing = compute_fingerprint(&repo.path, &facts, "abc", false).unwrap();
    let empty = compute_fingerprint(&repo.path, &RepoFacts::default(), "abc", false).unwrap();

    assert_eq!(with_missing, empty);
}
