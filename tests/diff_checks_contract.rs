mod support;
use lupa::checks::{check_diff, CheckKind};
use lupa::git::GitProvider;
use support::{commit_all, init_git, TempRepo};

#[test]
fn deterministic_checks_flag_secret_todo_large_file_and_missing_lockfile() {
    let repo = TempRepo::new();
    init_git(&repo.path);
    repo.write("README.md", "base\n");
    commit_all(&repo.path, "first");
    support::git(&repo.path, &["branch", "base"]);

    // Manifiesto sin lockfile: debe marcar MissingLockfile.
    repo.write(
        "Cargo.toml",
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n",
    );
    // Archivo grande (> 500 KiB) para LargeFile.
    let big = "x".repeat(600 * 1024);
    repo.write("big.txt", &big);
    // Secreto y TODO en lineas agregadas.
    repo.write(
        "src/main.rs",
        "fn main() {\n    let api_key = \"sk-live-SECRETVALUE\";\n    // TODO: quitar esto\n}\n",
    );
    commit_all(&repo.path, "second");

    let git = GitProvider::new(&repo.path).unwrap();
    let diff = git.diff_unified("base", "HEAD").unwrap();
    let findings = check_diff(&repo.path, &diff).unwrap();

    let kinds: Vec<CheckKind> = findings.iter().map(|f| f.kind).collect();
    assert!(kinds.contains(&CheckKind::Secret), "findings: {findings:?}");
    assert!(kinds.contains(&CheckKind::Todo), "findings: {findings:?}");
    assert!(
        kinds.contains(&CheckKind::LargeFile),
        "findings: {findings:?}"
    );
    assert!(
        kinds.contains(&CheckKind::MissingLockfile),
        "findings: {findings:?}"
    );

    for finding in &findings {
        assert!(
            !finding.message.contains("SECRETVALUE"),
            "leak: {finding:?}"
        );
        assert!(!finding.path.contains("SECRETVALUE"), "leak: {finding:?}");
    }

    let secret = findings
        .iter()
        .find(|f| f.kind == CheckKind::Secret)
        .expect("secret finding");
    assert_eq!(secret.path, "src/main.rs");
    assert_eq!(secret.line, Some(2));
}
