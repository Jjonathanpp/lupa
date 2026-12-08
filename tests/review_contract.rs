mod support;
use lupa::checks::CheckKind;
use lupa::explanation::Consent;
use lupa::git::GitProvider;
use lupa::review::{build_dossier, review_diff, AiReview};
use std::io;
use support::{commit_all, init_git, TempRepo};

/// Envuelve el texto del modelo en la respuesta OpenAI que espera `llm::generate`.
fn reply_transport(reply: &'static str) -> impl Fn(&str, &str) -> io::Result<String> {
    move |_: &str, _: &str| {
        Ok(serde_json::json!({
            "choices": [{ "message": { "content": reply } }]
        })
        .to_string())
    }
}

#[test]
fn review_diff_validates_findings_and_degrades_without_ai() {
    let repo = TempRepo::new();
    init_git(&repo.path);
    repo.write("src/app.rs", "fn main() {\n    println!(\"hola\");\n}\n");
    commit_all(&repo.path, "first");
    support::git(&repo.path, &["branch", "base"]);

    repo.write(
        "src/app.rs",
        "fn main() {\n    println!(\"hola\");\n    // TODO: borrar\n}\n",
    );
    commit_all(&repo.path, "second");

    let git = GitProvider::new(&repo.path).unwrap();
    let diff = git.diff_unified("base", "HEAD").unwrap();
    let dossier = build_dossier(&diff, 4_000);

    // La IA devuelve una afirmacion inventada sin cita y otra con cita valida.
    let reply = "esto es una invencion sin evidencia\nla funcion main imprime hola [src/app.rs:2]";
    let with_ai = review_diff(
        &repo.path,
        &diff,
        &dossier,
        Some(Consent::for_dossier(&dossier)),
        &reply_transport(reply),
    )
    .unwrap();

    assert!(
        with_ai
            .findings
            .iter()
            .any(|item| item.kind == CheckKind::Todo),
        "findings: {:?}",
        with_ai.findings
    );
    let AiReview::Validated(text) = &with_ai.ai else {
        panic!("se esperaba revision IA validada, fue {:?}", with_ai.ai);
    };
    assert!(text.contains("no lo sé"), "texto: {text}");
    assert!(text.contains("[src/app.rs:2]"), "texto: {text}");
    assert!(!text.contains("invencion"), "texto: {text}");

    // Sin servidor de IA: degrada a hallazgos deterministas sin fallar.
    let without_ai = review_diff(
        &repo.path,
        &diff,
        &dossier,
        Some(Consent::for_dossier(&dossier)),
        &|_: &str, _: &str| Err(io::Error::other("sin servidor")),
    )
    .unwrap();
    assert_eq!(without_ai.ai, AiReview::Unavailable);
    assert_eq!(without_ai.findings.len(), with_ai.findings.len());

    // Sin consentimiento no se envia nada y el resultado determinista sigue.
    let skipped = review_diff(&repo.path, &diff, &dossier, None, &|_: &str,
                                                                   _: &str|
     -> io::Result<
        String,
    > {
        panic!("no debe enviar sin consentimiento")
    })
    .unwrap();
    assert_eq!(skipped.ai, AiReview::Skipped);
    assert_eq!(skipped.findings.len(), with_ai.findings.len());
}
