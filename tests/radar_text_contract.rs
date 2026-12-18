use lupa::domain::{
    Claim, EvidenceRef, GitFacts, RadarCard, RepoFacts, RiskFacts, RiskKind, Severity,
};
use lupa::radar::render_text;

fn cite(path: &str, line: u32) -> Vec<EvidenceRef> {
    vec![EvidenceRef {
        path: path.to_string(),
        line: Some(line),
    }]
}

fn card(risks: usize) -> RadarCard {
    RadarCard {
        repo_id: "C:/code/demo".to_string(),
        fingerprint: "c".repeat(64),
        generated_at: "2026-12-09T00:00:00Z".to_string(),
        from_cache: false,
        facts: RepoFacts {
            languages: vec![Claim {
                text: "Rust".to_string(),
                evidence: cite("Cargo.toml", 2),
            }],
            start_commands: vec![Claim {
                text: "cargo run".to_string(),
                evidence: cite("README.md", 6),
            }],
            git: GitFacts {
                branch: "main".to_string(),
                head: "abc1234".to_string(),
                head_full: "a".repeat(40),
                last_commit_subject: "init".to_string(),
                commit_count: 42,
                dirty: true,
            },
            risks: (1..=risks as u32)
                .map(|line| RiskFacts {
                    kind: RiskKind::Todo,
                    message: format!("TODO en src/lib.rs:{line}"),
                    severity: Severity::Warn,
                    evidence: cite("src/lib.rs", line),
                })
                .collect(),
            ..RepoFacts::default()
        },
    }
}

#[test]
fn plain_text_has_summary_sections_and_citations() {
    let text = render_text(&card(2), false);
    let first = text.lines().next().unwrap();
    assert_eq!(first, "▓▓▓ RADAR — demo");
    assert!(
        text.contains("rama main · HEAD abc1234 · 42 commits · ● con cambios sin confirmar"),
        "{text}"
    );
    for needle in [
        "STACK",
        "Rust",
        "Cargo.toml:2",
        "ARRANQUE",
        "cargo run",
        "RIESGOS (2)",
        "TODO / FIXME",
    ] {
        assert!(text.contains(needle), "falta {needle:?} en:\n{text}");
    }
    assert!(text.contains("tests: no detectado"), "{text}");
    assert!(
        !text.contains('\u{1b}'),
        "sin colores fuera de una terminal"
    );
}

#[test]
fn long_risk_groups_are_cut_with_a_count() {
    let text = render_text(&card(9), false);
    assert!(text.contains("4 más"), "{text}");
}

#[test]
fn color_mode_uses_ansi_escapes() {
    assert!(render_text(&card(0), true).contains("\u{1b}["));
}
