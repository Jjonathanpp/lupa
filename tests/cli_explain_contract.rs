mod support;

use lupa::explain_cli::run_explain;
use lupa::llm::ENDPOINT;
use std::cell::Cell;
use std::io;
use support::{commit_all, init_git, snapshot_files, TempRepo};

fn seed_repo() -> TempRepo {
    let repo = TempRepo::new();
    init_git(&repo.path);
    repo.write(
        "Cargo.toml",
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n",
    );
    repo.write("README.md", "# demo\n");
    commit_all(&repo.path, "init");
    repo
}

fn text(bytes: Vec<u8>) -> String {
    String::from_utf8(bytes).expect("salida UTF-8")
}

#[test]
fn explain_without_consent_prints_fixed_error_and_does_not_call_transport() {
    let repo = seed_repo();
    let data = TempRepo::new();
    let calls = Cell::new(0);
    let transport = |_: &str, _: &str| {
        calls.set(calls.get() + 1);
        Ok("no debe usarse".to_string())
    };
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();

    let code = run_explain(
        &repo.path,
        &data.path,
        false,
        &transport,
        &mut stdout,
        &mut stderr,
    )
    .expect("escribir salida no debe fallar");

    assert_eq!(code, 1);
    assert_eq!(text(stdout), "");
    assert_eq!(text(stderr), "consentimiento requerido\n");
    assert_eq!(calls.get(), 0, "sin aprobación no se envía nada");
}

#[test]
fn explain_with_consent_prints_validated_text_and_reuses_cache() {
    let repo = seed_repo();
    let data = TempRepo::new();
    let calls = Cell::new(0);
    let ok = |endpoint: &str, body: &str| {
        calls.set(calls.get() + 1);
        assert_eq!(endpoint, ENDPOINT);
        assert!(
            body.contains("Cargo.toml"),
            "el dossier debe llevar el manifiesto: {body}"
        );
        Ok(r#"{"choices":[{"message":{"role":"assistant","content":"El proyecto es demo [README.md:1]"}}]}"#.to_string())
    };
    let before = snapshot_files(&repo.path);
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();

    let code = run_explain(&repo.path, &data.path, true, &ok, &mut stdout, &mut stderr)
        .expect("escribir salida no debe fallar");

    assert_eq!(code, 0);
    assert_eq!(text(stdout), "El proyecto es demo [README.md:1]\n");
    assert_eq!(text(stderr), "");
    assert_eq!(calls.get(), 1);
    assert_eq!(
        snapshot_files(&repo.path),
        before,
        "el repo no debe cambiar"
    );

    let forbidden = |_: &str, _: &str| {
        calls.set(calls.get() + 1);
        Err(io::Error::other("no debe llamarse"))
    };
    let mut stdout2 = Vec::new();
    let mut stderr2 = Vec::new();
    let code2 = run_explain(
        &repo.path,
        &data.path,
        true,
        &forbidden,
        &mut stdout2,
        &mut stderr2,
    )
    .expect("escribir salida no debe fallar");

    assert_eq!(code2, 0);
    assert_eq!(text(stdout2), "El proyecto es demo [README.md:1]\n");
    assert_eq!(text(stderr2), "");
    assert_eq!(calls.get(), 1, "la segunda respuesta viene de la caché");
    assert_eq!(snapshot_files(&repo.path), before);
}

#[test]
fn explain_without_llm_prints_fixed_server_error_without_leaking_details() {
    let repo = seed_repo();
    let data = TempRepo::new();
    let calls = Cell::new(0);
    let fail = |_: &str, _: &str| {
        calls.set(calls.get() + 1);
        Err(io::Error::other("sk-secreto"))
    };
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();

    let code = run_explain(
        &repo.path,
        &data.path,
        true,
        &fail,
        &mut stdout,
        &mut stderr,
    )
    .expect("escribir salida no debe fallar");
    let stderr = text(stderr);

    assert_eq!(code, 1);
    assert_eq!(text(stdout), "");
    assert_eq!(stderr, "servidor de IA local no disponible\n");
    assert!(!stderr.contains("sk-secreto"), "no debe filtrar la causa");
    assert_eq!(calls.get(), 1);
}

#[test]
fn explain_with_cache_failure_prints_fixed_cache_error_and_does_not_send() {
    let repo = seed_repo();
    let data = TempRepo::new();
    let cache = data.path.join("cache");
    std::fs::create_dir_all(&cache).expect("crear cache");
    std::fs::write(cache.join("explanation"), "no es un directorio").expect("plantar archivo");
    let calls = Cell::new(0);
    let forbidden = |_: &str, _: &str| {
        calls.set(calls.get() + 1);
        Err(io::Error::other("no debe llamarse"))
    };
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();

    let code = run_explain(
        &repo.path,
        &data.path,
        true,
        &forbidden,
        &mut stdout,
        &mut stderr,
    )
    .expect("escribir salida no debe fallar");

    assert_eq!(code, 1);
    assert_eq!(text(stdout), "");
    assert_eq!(text(stderr), "caché no disponible\n");
    assert_eq!(calls.get(), 0, "un fallo de caché nunca envía el dossier");
}

#[test]
fn explain_rejects_data_dir_inside_repo_without_writing() {
    let repo = seed_repo();
    let inside = repo.path.join("data");
    let calls = Cell::new(0);
    let forbidden = |_: &str, _: &str| {
        calls.set(calls.get() + 1);
        Err(io::Error::other("no debe llamarse"))
    };
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();

    let code = run_explain(
        &repo.path,
        &inside,
        true,
        &forbidden,
        &mut stdout,
        &mut stderr,
    )
    .expect("escribir salida no debe fallar");
    let stderr = text(stderr);

    assert_eq!(code, 4);
    assert_eq!(text(stdout), "");
    assert!(
        stderr.contains("no puede estar dentro del repo"),
        "mensaje inesperado: {stderr:?}"
    );
    assert!(!inside.exists(), "no debe crear el directorio");
    assert_eq!(calls.get(), 0);
}
