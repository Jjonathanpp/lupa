use lupa::domain::{RadarCard, RiskKind};
use lupa::git::GitProvider;
use lupa::radar::build_card;
use std::path::Path;

const DEMO: &str = "C:/Users/jonat/Documents/rust/lupa-demo";

fn card() -> RadarCard {
    let repo = Path::new(DEMO);
    let git = GitProvider::new(repo).expect("demo debe ser un repo git");
    build_card(repo, &git).expect("debe construir la ficha")
}

#[test]
fn radar_card_detects_rust_manifest_license_entrypoint_and_start_commands() {
    let card = card();
    let facts = &card.facts;

    let rust = facts
        .languages
        .iter()
        .find(|claim| claim.text == "Rust")
        .expect("debe detectar Rust");
    assert!(rust
        .evidence
        .iter()
        .any(|e| e.path == "Cargo.toml" && e.line == Some(2)));

    let license = facts.license.as_ref().expect("debe detectar licencia");
    assert_eq!(license.text, "MIT");
    assert!(license
        .evidence
        .iter()
        .any(|e| e.path == "Cargo.toml" && e.line == Some(5)));

    assert!(facts.entry_points.iter().any(|claim| {
        claim.text == "src/main.rs"
            && claim
                .evidence
                .iter()
                .any(|e| e.path == "src/main.rs" && e.line == Some(1))
    }));

    let run = facts
        .start_commands
        .iter()
        .find(|claim| claim.text == "cargo run")
        .expect("debe detectar cargo run");
    assert!(run
        .evidence
        .iter()
        .any(|e| e.path == "README.md" && e.line == Some(6)));

    assert_eq!(card.fingerprint.len(), 64);
    assert!(card
        .fingerprint
        .chars()
        .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));
    assert!(!card.from_cache);
}

#[test]
fn radar_card_includes_git_facts() {
    let git = &card().facts.git;
    assert_eq!(git.branch, "feature");
    assert_eq!(git.head.len(), 7);
    assert_eq!(git.head_full.len(), 40);
    assert!(git.head_full.chars().all(|c| c.is_ascii_hexdigit()));
    assert_eq!(git.head, git.head_full[..7]);
    assert_eq!(git.last_commit_subject, "add change");
    assert_eq!(git.commit_count, 2);
    assert!(!git.dirty);
}

#[test]
fn radar_card_detects_tests_ci_and_simple_risks() {
    let facts = card().facts;

    assert!(facts.tests_detected.iter().any(|claim| {
        claim.text == "tests"
            && claim
                .evidence
                .iter()
                .any(|e| e.path == "tests" && e.line.is_none())
    }));
    assert!(facts.ci_detected.iter().any(|claim| {
        claim
            .evidence
            .iter()
            .any(|e| e.path == ".github/workflows/ci.yml" && e.line == Some(1))
    }));
    assert!(facts.risks.iter().any(|risk| {
        risk.kind == RiskKind::Todo
            && risk
                .evidence
                .iter()
                .any(|e| e.path == "README.md" && e.line == Some(11))
    }));
    assert!(!facts
        .risks
        .iter()
        .any(|risk| risk.kind == RiskKind::MissingLockfile));
    assert!(facts.risks.len() <= 5);
}
