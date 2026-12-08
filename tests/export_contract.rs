use lupa::checks::{CheckFinding, CheckKind};
use lupa::domain::CommitInfo;
use lupa::export::{render, PrSummary};

fn commit() -> CommitInfo {
    CommitInfo {
        hash: "abcdef1234567890".to_string(),
        short_hash: "abcdef1".to_string(),
        author_name: "Ana".to_string(),
        author_email: "ana@example.com".to_string(),
        date: "2026-12-08".to_string(),
        subject: "feat: algo".to_string(),
    }
}

#[test]
fn export_pr_summary_markdown_has_fixed_sections() {
    let commits = vec![commit()];
    let files = vec!["src/app.rs".to_string()];
    let findings = vec![CheckFinding {
        kind: CheckKind::Todo,
        path: "src/app.rs".to_string(),
        line: Some(3),
        message: "TODO en src/app.rs:3".to_string(),
    }];
    let summary = PrSummary {
        from: "base",
        to: "HEAD",
        commits: &commits,
        files: &files,
        findings: &findings,
    };

    let markdown = render(&summary);

    for heading in [
        "## Resumen",
        "## Commits",
        "## Archivos",
        "## Hallazgos",
        "## Plan de pruebas",
    ] {
        assert!(
            markdown.contains(heading),
            "falta {heading} en:\n{markdown}"
        );
    }
    assert!(markdown.contains("base..HEAD"), "markdown:\n{markdown}");
    assert!(markdown.contains("feat: algo"), "markdown:\n{markdown}");
    assert!(markdown.contains("src/app.rs"), "markdown:\n{markdown}");
    assert!(markdown.contains("- [ ]"), "markdown:\n{markdown}");
    assert_eq!(
        markdown,
        render(&summary),
        "el render debe ser determinista"
    );
    assert!(
        !markdown.contains("ana@example.com"),
        "no debe publicar el email: \n{markdown}"
    );

    let empty = render(&PrSummary {
        from: "base",
        to: "HEAD",
        commits: &[],
        files: &[],
        findings: &[],
    });
    assert!(empty.contains("Sin hallazgos"), "markdown:\n{empty}");
    for heading in ["## Resumen", "## Commits", "## Archivos", "## Hallazgos"] {
        assert!(empty.contains(heading), "falta {heading} en:\n{empty}");
    }
}
