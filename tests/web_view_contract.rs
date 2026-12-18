use lupa::domain::{
    Claim, EvidenceRef, GitFacts, RadarCard, RepoFacts, RiskFacts, RiskKind, Severity,
};
use lupa::web::render_card;

fn cite(path: &str, line: u32) -> Vec<EvidenceRef> {
    vec![EvidenceRef {
        path: path.to_string(),
        line: Some(line),
    }]
}

fn todo(line: u32) -> RiskFacts {
    RiskFacts {
        kind: RiskKind::Todo,
        message: format!("TODO en src/lib.rs:{line}"),
        severity: Severity::Warn,
        evidence: cite("src/lib.rs", line),
    }
}

fn card(dirty: bool, risks: Vec<RiskFacts>) -> RadarCard {
    RadarCard {
        repo_id: "C:/code/demo".to_string(),
        fingerprint: "b".repeat(64),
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
                dirty,
            },
            risks,
            ..RepoFacts::default()
        },
    }
}

#[test]
fn header_shows_repo_name_branch_and_clean_state() {
    let html = render_card(&card(false, Vec::new()));
    assert!(html.contains("<h1>Radar"), "contrato S-021");
    assert!(html.contains("class=\"repo-name\">demo<"), "{html}");
    assert!(html.contains("class=\"badge ok\">limpio<"), "{html}");

    let dirty = render_card(&card(true, Vec::new()));
    assert!(
        dirty.contains("class=\"badge warn\">con cambios sin confirmar<"),
        "{dirty}"
    );
}

#[test]
fn summary_tiles_count_languages_commits_and_risks() {
    let html = render_card(&card(false, vec![todo(1), todo(2)]));
    for tile in [
        "<span class=\"stat-value\">1</span><span class=\"stat-label\">lenguajes</span>",
        "<span class=\"stat-value\">42</span><span class=\"stat-label\">commits</span>",
        "<span class=\"stat-value\">2</span><span class=\"stat-label\">riesgos</span>",
        "<span class=\"stat-value\">no</span><span class=\"stat-label\">tests</span>",
    ] {
        assert!(html.contains(tile), "falta {tile} en {html}");
    }
}

#[test]
fn citations_render_as_chips_and_commands_as_code() {
    let html = render_card(&card(false, Vec::new()));
    assert!(
        html.contains("<span class=\"cite\">Cargo.toml:2</span>"),
        "{html}"
    );
    assert!(html.contains("<code>cargo run</code>"), "{html}");
}

#[test]
fn risks_are_grouped_with_readable_labels_and_long_lists_fold() {
    let risks: Vec<RiskFacts> = (1..=12).map(todo).collect();
    let html = render_card(&card(false, risks));
    assert!(html.contains("TODO / FIXME"), "{html}");
    assert!(html.contains("<span class=\"count\">12</span>"), "{html}");
    assert!(html.contains("class=\"badge warn\">aviso<"), "{html}");
    assert!(!html.contains("Warn ·"), "sin texto de depuración: {html}");
    assert!(
        html.contains("<details><summary>ver 4 más</summary>"),
        "{html}"
    );
}

#[test]
fn missing_tests_and_ci_say_not_detected_instead_of_hiding() {
    let html = render_card(&card(false, Vec::new()));
    assert!(html.contains("<h2>Pruebas</h2>"), "{html}");
    assert!(
        html.contains("<p class=\"empty\">no detectado</p>"),
        "{html}"
    );
}

#[test]
fn page_stays_self_contained() {
    let html = render_card(&card(true, (1..=12).map(todo).collect()));
    for forbidden in ["<script", "http://", "https://", "@import", "fetch("] {
        assert!(!html.contains(forbidden), "html contiene {forbidden}");
    }
}
