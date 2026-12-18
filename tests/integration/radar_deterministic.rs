#[path = "../support/mod.rs"]
mod support;

use lupa::domain::{RadarCard, RiskKind};
use lupa::git::GitProvider;
use lupa::radar::build_card;
use std::path::Path;
use support::{commit_all, git, init_git, TempRepo};

fn demo_repo() -> TempRepo {
    let repo = TempRepo::new();
    repo.write(
        "Cargo.toml",
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\nlicense = \"MIT\"\n",
    );
    repo.write("Cargo.lock", "lockfile placeholder\n");
    repo.write("LICENSE", "MIT License\n");
    repo.write(
        "README.md",
        "# demo\nDemo para probar Radar.\n\n## Arrancar\n```bash\ncargo run\ncargo test\n```\n\n## Pendiente\nTODO: limpiar este ejemplo.\n",
    );
    repo.write(
        ".github/workflows/ci.yml",
        "name: ci\non: [push]\njobs:\n  test:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v4\n      - run: cargo test\n",
    );
    repo.write("src/main.rs", "fn main() {}\n");
    std::fs::create_dir_all(repo.path.join("tests")).unwrap();

    init_git(&repo.path);
    commit_all(&repo.path, "init demo");
    git(&repo.path, &["branch", "-M", "main"]);
    git(&repo.path, &["checkout", "-q", "-b", "feature"]);
    repo.write("src/main.rs", "fn main() {}\n// cambio\n");
    commit_all(&repo.path, "add change");
    repo
}

fn card_for(repo: &TempRepo) -> RadarCard {
    let git = GitProvider::new(Path::new(&repo.path)).expect("demo debe ser un repo git");
    build_card(&repo.path, &git).expect("debe construir la ficha")
}

#[test]
fn radar_card_detects_rust_manifest_license_entrypoint_and_start_commands() {
    let repo = demo_repo();
    let card = card_for(&repo);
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
    let repo = demo_repo();
    let git = &card_for(&repo).facts.git;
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
    let repo = demo_repo();
    let facts = card_for(&repo).facts;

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
