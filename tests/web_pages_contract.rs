mod support;

use lupa::dossier;
use lupa::explanation_cache;
use lupa::git::GitProvider;
use lupa::ledger;
use lupa::llm::{MODEL, PROMPT_VERSION};
use lupa::review::MAX_DOSSIER_CHARS;
use serde_json::Value;
use std::path::Path;
use support::web::{body, get, http_raw, post_json, seed_demo_repo, start_server};
use support::{commit_all, env_lock, git, init_git, EnvGuard, TempRepo};

fn assert_spa_shell(response: &str, target: &str) {
    assert!(
        response.starts_with("HTTP/1.1 200 OK\r\n"),
        "{target}: {response}"
    );
    assert!(
        response.contains(
            "Content-Security-Policy: default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline' https://fonts.googleapis.com; connect-src 'self'; font-src 'self' https://fonts.gstatic.com; form-action 'self'; base-uri 'none'; frame-ancestors 'none'\r\n"
        ),
        "{target}: {response}"
    );
    let page = body(response);
    assert!(
        page.contains("<div id=\"root\"></div>"),
        "{target} sin root div: {page}"
    );
    assert!(
        page.contains("type=\"module\""),
        "{target} sin module script: {page}"
    );
    assert!(page.contains("lupa — Radar local"), "{target}: {page}");
}

fn seed_range_repo() -> TempRepo {
    let repo = TempRepo::new();
    init_git(&repo.path);
    repo.write("README.md", "# demo\n");
    commit_all(&repo.path, "first");
    git(&repo.path, &["branch", "base"]);
    repo.write(
        "src/app.rs",
        "fn main() {\n    // TODO: borrar\n    println!(\"hola\");\n}\n",
    );
    commit_all(&repo.path, "feat: segundo cambio");
    repo
}

fn parse_json_body(response: &str) -> Value {
    let body = body(response);
    serde_json::from_str(body).expect("respuesta debe ser JSON válido")
}

#[test]
fn every_route_serves_spa_shell_with_strict_csp() {
    let _guard = env_lock();
    let _git = EnvGuard::remove("LUPA_GIT_BIN");
    let repo = seed_demo_repo();
    let data = TempRepo::new();
    let server = start_server(&repo.path, &data.path);

    for target in ["/", "/historial", "/resumen", "/explicar"] {
        let response = get(server.port, target);
        assert_spa_shell(&response, target);
    }

    // API endpoints should return JSON
    let radar_resp = get(server.port, "/api/radar");
    assert!(radar_resp.starts_with("HTTP/1.1 200 OK\r\n"));
    let radar = parse_json_body(&radar_resp);
    assert!(radar.get("facts").is_some());
    assert!(radar.get("fingerprint").is_some());

    let history_resp = get(server.port, "/api/history");
    assert!(history_resp.starts_with("HTTP/1.1 200 OK\r\n"));
    let history = parse_json_body(&history_resp);
    assert!(history.get("entries").is_some());
}

#[test]
fn history_page_loads_entries_via_api() {
    let _guard = env_lock();
    let _git = EnvGuard::remove("LUPA_GIT_BIN");
    let repo = seed_demo_repo();
    let data = TempRepo::new();
    let server = start_server(&repo.path, &data.path);

    // Initially empty via API
    let empty_resp = get(server.port, "/api/history");
    let empty = parse_json_body(&empty_resp);
    assert_eq!(empty["entries"].as_array().unwrap().len(), 0);
    assert!(!data.path.join(ledger::FILE_NAME).exists());

    // Add entries via ledger (oldest first)
    ledger::append(&data.path, "explain", "Primera entrada").unwrap();
    ledger::append(
        &data.path,
        "export",
        "token=sk-secreto <script>alert(1)</script>",
    )
    .unwrap();

    // API should return entries in insertion order (oldest first)
    let response = get(server.port, "/api/history");
    assert!(response.starts_with("HTTP/1.1 200 OK\r\n"));
    let page = parse_json_body(&response);
    let entries = page["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 2);

    // Check redaction and escaping in API response (oldest first)
    let oldest = &entries[0];
    assert!(oldest["detail"]
        .as_str()
        .unwrap()
        .contains("Primera entrada"));

    let newest = &entries[1];
    let detail = newest["detail"].as_str().unwrap();
    assert!(detail.contains("[REDACTED]"));
    // JSON API returns redacted but not HTML-escaped (frontend handles escaping)
    assert!(detail.contains("<script>"));
    assert!(!detail.contains("sk-secreto"));
}

#[test]
fn summary_api_generates_deterministic_markdown_and_records_export() {
    let _guard = env_lock();
    let _git = EnvGuard::remove("LUPA_GIT_BIN");
    let repo = seed_range_repo();
    let data = TempRepo::new();
    let server = start_server(&repo.path, &data.path);

    // Generate summary via API
    let generated = get(server.port, "/api/summary?from=base&to=HEAD");
    assert!(generated.starts_with("HTTP/1.1 200 OK\r\n"), "{generated}");
    let page = parse_json_body(&generated);
    let markdown = page["markdown"].as_str().unwrap();
    for needle in [
        "## Resumen",
        "## Commits",
        "## Archivos",
        "## Hallazgos",
        "feat: segundo cambio",
        "src/app.rs",
        "TODO",
    ] {
        assert!(markdown.contains(needle), "falta {needle} en {markdown}");
    }
    assert!(!markdown.contains("tdd@example.com"), "{markdown}");

    let entries = ledger::read(&data.path).unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].action, "export");
    assert!(entries[0].detail.contains("base..HEAD"), "{:?}", entries[0]);

    // Encoded params
    let encoded = get(server.port, "/api/summary?from=bas%65&to=HEAD");
    assert!(encoded.starts_with("HTTP/1.1 200 OK\r\n"), "{encoded}");
    assert_eq!(ledger::read(&data.path).unwrap().len(), 2);

    // Invalid from
    let invalid = get(server.port, "/api/summary?from=no-existe&to=HEAD");
    assert!(
        invalid.starts_with("HTTP/1.1 400 Bad Request\r\n"),
        "{invalid}"
    );
    assert_eq!(ledger::read(&data.path).unwrap().len(), 2);

    // Incomplete params
    let incomplete = get(server.port, "/api/summary?from=base");
    assert!(
        incomplete.starts_with("HTTP/1.1 400 Bad Request\r\n"),
        "{incomplete}"
    );
    assert_eq!(ledger::read(&data.path).unwrap().len(), 2);
}

#[test]
fn explain_preview_api_shows_redacted_dossier_without_sending() {
    let _guard = env_lock();
    let _git = EnvGuard::remove("LUPA_GIT_BIN");
    let repo = seed_demo_repo();
    let data = TempRepo::new();
    let server = start_server(&repo.path, &data.path);

    // GET /api/explain returns preview
    let response = get(server.port, "/api/explain");
    assert!(response.starts_with("HTTP/1.1 200 OK\r\n"), "{response}");
    let page = parse_json_body(&response);
    let dossier = page["dossier"].as_str().unwrap();
    let token = page["token"].as_str().unwrap();
    let fingerprint = page["fingerprint"].as_str().unwrap();

    assert!(dossier.contains("Cargo.toml"), "dossier: {dossier}");
    assert!(
        !dossier.contains(repo.path.to_str().unwrap()),
        "ruta absoluta filtrada: {dossier}"
    );
    assert_eq!(token.len(), 64);
    assert_eq!(fingerprint.len(), 64);
    assert!(token.chars().all(|c| c.is_ascii_hexdigit()));
    assert!(fingerprint.chars().all(|c| c.is_ascii_hexdigit()));
    assert!(!data.path.join(ledger::FILE_NAME).exists());
}

#[test]
fn post_explain_without_consent_or_with_tampered_token_never_sends() {
    let _guard = env_lock();
    let _git = EnvGuard::remove("LUPA_GIT_BIN");
    let repo = seed_demo_repo();
    let data = TempRepo::new();
    let server = start_server(&repo.path, &data.path);

    let preview_resp = get(server.port, "/api/explain");
    let preview = parse_json_body(&preview_resp);
    let token = preview["token"].as_str().unwrap();
    let fingerprint = preview["fingerprint"].as_str().unwrap();

    // Without consent
    let without = post_json(
        server.port,
        "/api/explain",
        serde_json::json!({
            "token": token,
            "fingerprint": fingerprint,
        }),
    );
    assert!(
        without.starts_with("HTTP/1.1 400 Bad Request\r\n"),
        "{without}"
    );
    assert!(body(&without).contains("consentimiento"), "{without}");
    assert!(!data.path.join(ledger::FILE_NAME).exists());

    // With consent=no
    let refused = post_json(
        server.port,
        "/api/explain",
        serde_json::json!({
            "token": token,
            "fingerprint": fingerprint,
            "consent": "no",
        }),
    );
    assert!(
        refused.starts_with("HTTP/1.1 400 Bad Request\r\n"),
        "{refused}"
    );
    assert!(!data.path.join(ledger::FILE_NAME).exists());

    // Bad token
    let bad_token = "0".repeat(64);
    let tampered = post_json(
        server.port,
        "/api/explain",
        serde_json::json!({
            "token": bad_token,
            "fingerprint": fingerprint,
            "consent": "yes",
        }),
    );
    assert!(
        tampered.starts_with("HTTP/1.1 409 Conflict\r\n"),
        "{tampered}"
    );
    assert!(body(&tampered).contains("cambiaron"), "{tampered}");
    assert!(!data.path.join(ledger::FILE_NAME).exists());

    // Stale fingerprint
    repo.write("README.md", "# demo\n\nnuevo texto\n\ncargo run\n");
    let stale = post_json(
        server.port,
        "/api/explain",
        serde_json::json!({
            "token": token,
            "fingerprint": fingerprint,
            "consent": "yes",
        }),
    );
    assert!(stale.starts_with("HTTP/1.1 409 Conflict\r\n"), "{stale}");
    assert!(!data.path.join(ledger::FILE_NAME).exists());
}

#[test]
fn post_explain_with_consent_validates_cached_answer_and_records_ledger() {
    let _guard = env_lock();
    let _git = EnvGuard::remove("LUPA_GIT_BIN");
    let repo = seed_demo_repo();
    let data = TempRepo::new();

    let git = GitProvider::new(&repo.path).unwrap();
    let card = lupa::radar::build_card(&repo.path, &git).unwrap();
    let dossier = dossier::build(&card, MAX_DOSSIER_CHARS);
    let key = explanation_cache::key(&card.fingerprint, &dossier, MODEL, PROMPT_VERSION);
    let raw = "El proyecto es demo [README.md:1]\nEl proyecto usa magia [README.md:1]";
    explanation_cache::save(&data.path, &key, raw).unwrap();

    let server = start_server(&repo.path, &data.path);
    let preview_resp = get(server.port, "/api/explain");
    let preview = parse_json_body(&preview_resp);
    let token = preview["token"].as_str().unwrap();
    let fingerprint = preview["fingerprint"].as_str().unwrap();
    assert_eq!(fingerprint, card.fingerprint);

    let response = post_json(
        server.port,
        "/api/explain",
        serde_json::json!({
            "token": token,
            "fingerprint": fingerprint,
            "consent": "yes",
        }),
    );
    assert!(response.starts_with("HTTP/1.1 200 OK\r\n"), "{response}");
    let page = parse_json_body(&response);
    let explanation = page["validated"].as_str().unwrap();
    assert!(
        explanation.contains("El proyecto es demo [README.md:1]"),
        "{explanation}"
    );
    assert!(explanation.contains("no lo sé"), "{explanation}");
    assert!(!explanation.contains("usa magia"), "{explanation}");

    let entries = ledger::read(&data.path).unwrap();
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert_eq!(entries[0].action, "explain");
    assert!(
        entries[0].detail.contains("explicación validada"),
        "{entries:?}"
    );

    // History API should show the entry
    let history_resp = get(server.port, "/api/history");
    let history = parse_json_body(&history_resp);
    let entries = history["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 1);
    assert!(entries[0]["detail"]
        .as_str()
        .unwrap()
        .contains("explicación validada"));
}

#[test]
fn wrong_methods_unknown_routes_oversized_bodies_and_bad_hosts_are_rejected() {
    let _guard = env_lock();
    let _git = EnvGuard::remove("LUPA_GIT_BIN");
    let repo = seed_demo_repo();
    let data = TempRepo::new();
    let server = start_server(&repo.path, &data.path);

    // POST to GET-only API endpoints
    let post_summary = post_json(
        server.port,
        "/api/summary",
        serde_json::json!({"from": "HEAD", "to": "HEAD"}),
    );
    assert!(
        post_summary.starts_with("HTTP/1.1 405 Method Not Allowed\r\n"),
        "{post_summary}"
    );
    assert!(post_summary.contains("Allow: GET\r\n"), "{post_summary}");

    let post_radar = post_json(server.port, "/api/radar", serde_json::json!({}));
    assert!(
        post_radar.starts_with("HTTP/1.1 405 Method Not Allowed\r\n"),
        "{post_radar}"
    );

    let post_unknown = post_json(server.port, "/api/no-existe", serde_json::json!({"x": 1}));
    assert!(
        post_unknown.starts_with("HTTP/1.1 404 Not Found\r\n"),
        "{post_unknown}"
    );

    // Oversized body
    let big = "a".repeat(5000);
    let oversized = post_json(
        server.port,
        "/api/explain",
        serde_json::json!({"data": big}),
    );
    assert!(
        oversized.starts_with("HTTP/1.1 413 Payload Too Large\r\n"),
        "{oversized}"
    );

    // Evil host
    let evil_host = format!(
        "GET /api/history HTTP/1.1\r\nHost: atacante.example:{}\r\n\r\n",
        server.port
    );
    let response = http_raw(server.port, evil_host.as_bytes());
    assert!(
        response.starts_with("HTTP/1.1 403 Forbidden\r\n"),
        "{response}"
    );
    assert!(!response.contains("<h1>Historial"), "{response}");

    // Traversal attempt in query params
    let traversal = get(server.port, "/api/summary?from=../secreto&to=HEAD");
    assert!(
        traversal.starts_with("HTTP/1.1 400 Bad Request\r\n"),
        "{traversal}"
    );
    assert!(!traversal.contains("no-existe"), "{traversal}");
    assert!(!Path::new(&data.path.join(ledger::FILE_NAME)).exists());
}
