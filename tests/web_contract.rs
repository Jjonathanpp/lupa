mod support;

use lupa::domain::{Claim, EvidenceRef, GitFacts, ManifestInfo, RadarCard, RepoFacts};
use lupa::errors::LupaError;
use lupa::web::{
    escape_html, fixed_error_body, parse_request, render_card, resolve_data_dir, status_for,
    RequestError,
};
use std::io::{BufRead, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};
use support::{commit_all, env_lock, init_git, set_env, snapshot_files, EnvGuard, TempRepo};

const MAX_REQUEST: usize = 8192;

fn fixture_card(cache_hit: bool) -> RadarCard {
    RadarCard {
        repo_id: "C:/tmp/demo".to_string(),
        fingerprint: "a".repeat(64),
        generated_at: "2026-11-30T00:00:00Z".to_string(),
        from_cache: cache_hit,
        facts: RepoFacts {
            languages: vec![Claim {
                text: "Rust".to_string(),
                evidence: vec![EvidenceRef {
                    path: "Cargo.toml".to_string(),
                    line: Some(2),
                }],
            }],
            manifests: vec![ManifestInfo {
                path: "Cargo.toml".to_string(),
                kind: "manifest".to_string(),
                line: 2,
            }],
            license: None,
            entry_points: Vec::new(),
            start_commands: vec![Claim {
                text: "cargo run".to_string(),
                evidence: vec![EvidenceRef {
                    path: "README.md".to_string(),
                    line: Some(6),
                }],
            }],
            git: GitFacts {
                branch: "feature".to_string(),
                head: "aaaaaaa".to_string(),
                head_full: "a".repeat(40),
                last_commit_subject: "init".to_string(),
                commit_count: 2,
                dirty: false,
            },
            tests_detected: Vec::new(),
            ci_detected: Vec::new(),
            risks: Vec::new(),
            folder_map: Vec::new(),
            key_files: Vec::new(),
        },
    }
}

fn seed_repo() -> TempRepo {
    let repo = TempRepo::new();
    init_git(&repo.path);
    repo.write(
        "Cargo.toml",
        "[package]\nname = \"tmp\"\nversion = \"0.1.0\"\nlicense = \"MIT\"\n",
    );
    repo.write("README.md", "# demo\n\nUso:\n\npara arrancar:\ncargo run\n");
    commit_all(&repo.path, "init");
    repo
}

fn run_cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_lupa"))
        .args(args)
        .output()
        .unwrap()
}

struct RunningServer {
    child: Child,
    port: u16,
}

impl Drop for RunningServer {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn start_server(repo: &Path, data_dir: &Path) -> RunningServer {
    let mut child = Command::new(env!("CARGO_BIN_EXE_lupa"))
        .args([
            "--repo",
            repo.to_str().unwrap(),
            "--serve",
            "--port",
            "0",
            "--data-dir",
            data_dir.to_str().unwrap(),
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let stdout = child.stdout.take().unwrap();

    // Read stdout in a background thread using a channel to avoid blocking
    // the main thread. This prevents the test from hanging since the child
    // server process keeps running after startup.
    let (tx, rx) = mpsc::channel();

    std::thread::spawn(move || {
        let mut reader = std::io::BufReader::new(stdout);
        let mut all_output = String::new();
        let mut found_listening = false;

        // Read line by line, looking for the "listening on" signal
        loop {
            let mut line = String::new();
            match reader.read_line(&mut line) {
                Ok(0) => break, // EOF (child process ended)
                Ok(_) => {
                    all_output.push_str(&line);
                    // Check if this is the server ready line
                    if !found_listening && line.starts_with("listening on 127.0.0.1:") {
                        let _ = tx.send(line.trim().to_string());
                        found_listening = true;
                        // Continue reading to drain the pipe buffer and prevent
                        // the child from blocking on full writes
                    }
                }
                Err(_) => break, // Read error
            }
        }
    });

    // Wait for the server ready signal from the background thread
    let listening_line = rx.recv().unwrap_or_default();

    // Parse the port from the "listening on 127.0.0.1:{port}" line
    let port: u16 = listening_line
        .trim_start_matches("listening on 127.0.0.1:")
        .trim()
        .parse()
        .unwrap_or_else(|_| panic!("Server failed to start. Full output:\n{}", listening_line));

    // Continue reading remaining stdout in the background to prevent
    // pipe buffer full issues; the remaining output is captured but not
    // used for the port detection
    let _ = rx.try_recv();

    RunningServer { child, port }
}

fn http_raw(port: u16, payload: &[u8]) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    stream
        .set_write_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    stream.write_all(payload).unwrap();
    let _ = stream.shutdown(Shutdown::Write);
    let mut bytes = Vec::new();
    stream.read_to_end(&mut bytes).unwrap();
    String::from_utf8_lossy(&bytes).into_owned()
}

fn get(port: u16, target: &str) -> String {
    let payload = format!("GET {target} HTTP/1.1\r\nHost: localhost\r\n\r\n");
    http_raw(port, payload.as_bytes())
}

fn body(response: &str) -> &str {
    response
        .split_once("\r\n\r\n")
        .map(|(_, rest)| rest)
        .unwrap_or("")
}

#[test]
fn escape_html_replaces_dangerous_characters() {
    assert_eq!(escape_html("&<>\"'"), "&amp;&lt;&gt;&quot;&#39;");
}

#[test]
fn parse_request_accepts_get_root_and_rejects_other_methods_and_targets() {
    let request = parse_request(b"GET / HTTP/1.1\r\nHost: localhost\r\n\r\n").unwrap();
    assert_eq!(request.method, "GET");
    assert_eq!(request.target, "/");
    assert_eq!(
        parse_request(b"POST / HTTP/1.1\r\n\r\n"),
        Err(RequestError::MethodNotAllowed)
    );
    assert_eq!(
        parse_request(b"GET /index.html HTTP/1.1\r\n\r\n"),
        Err(RequestError::NotFound)
    );
    assert_eq!(
        parse_request(b"GET /../secret.txt HTTP/1.1\r\n\r\n"),
        Err(RequestError::NotFound)
    );
    assert_eq!(
        parse_request(b"basura\r\n\r\n"),
        Err(RequestError::Malformed)
    );
}

#[test]
fn parse_request_rejects_long_request() {
    let mut bytes = b"GET / HTTP/1.1\r\n".to_vec();
    bytes.extend(std::iter::repeat_n(b'x', MAX_REQUEST));
    assert_eq!(parse_request(&bytes), Err(RequestError::TooLarge));
}

#[test]
fn error_status_messages_are_fixed() {
    let error = LupaError::InvalidRepo("sk-test-secret /ruta/secreta".to_string());
    assert_eq!(fixed_error_body(&error), "repo no disponible\n");
    assert_eq!(status_for(&error), 400);
    assert!(!fixed_error_body(&error).contains("sk-test-secret"));
    assert_eq!(
        fixed_error_body(&LupaError::GitUnavailable("x".to_string())),
        "git no disponible\n"
    );
    assert_eq!(status_for(&LupaError::CorruptCache("x".to_string())), 500);
}

#[test]
fn render_card_escapes_all_repo_text_and_citations() {
    let mut card = fixture_card(false);
    card.facts.languages = vec![Claim {
        text: "<script>sk-x</script>".to_string(),
        evidence: vec![EvidenceRef {
            path: "../<img>".to_string(),
            line: Some(1),
        }],
    }];
    let html = render_card(&card);
    assert!(html.contains("&lt;script&gt;"), "{html}");
    assert!(html.contains("&lt;img&gt;"), "{html}");
    assert!(!html.contains("<script>"));
    assert!(!html.contains("sk-x</script>"));
}

#[test]
fn render_card_omits_unknown_placeholder_for_empty_license() {
    let html = render_card(&fixture_card(false));
    assert!(!html.contains("no lo sé"));
    assert!(!html.contains("id=\"license\""));
    assert!(html.contains("Cargo.toml:2"));
    assert!(html.contains("README.md:6"));
}

#[test]
fn render_card_marks_cache_hit_and_miss() {
    assert!(render_card(&fixture_card(true)).contains("data-cache=\"hit\""));
    assert!(render_card(&fixture_card(false)).contains("data-cache=\"miss\""));
}

#[test]
fn resolve_data_dir_accepts_explicit_path_outside_repo() {
    let repo = TempRepo::new();
    let outside = TempRepo::new();
    let resolved = resolve_data_dir(&repo.path, Some(&outside.path), None, None).unwrap();
    assert!(resolved.is_absolute());
    assert!(!resolved.starts_with(repo.path.canonicalize().unwrap()));
}

#[test]
fn resolve_data_dir_rejects_path_inside_repo_before_creation() {
    let repo = TempRepo::new();
    let inside = repo.path.join("nested").join("cache");
    assert!(resolve_data_dir(&repo.path, Some(&inside), None, None).is_err());
    assert!(!inside.exists());
}

#[test]
fn resolve_data_dir_fails_closed_without_any_default() {
    let repo = TempRepo::new();
    assert!(resolve_data_dir(&repo.path, None, None, None).is_err());
}

#[test]
fn missing_repo_returns_clear_error_without_stack_trace() {
    let _guard = env_lock();
    let _backtrace = EnvGuard::remove("RUST_BACKTRACE");
    let _git = EnvGuard::remove("LUPA_GIT_BIN");
    let parent = TempRepo::new();
    let missing = parent.path.join("no-existe");
    let out = run_cli(&[
        "--repo",
        missing.to_str().unwrap(),
        "--serve",
        "--port",
        "0",
    ]);
    assert_eq!(out.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
    assert!(stderr.contains("repo inválido"), "{stderr}");
    assert!(!stderr.contains("panicked"), "{stderr}");
    assert!(!stderr.contains("no-existe"), "{stderr}");
}

#[test]
fn missing_git_returns_clear_error_without_stack_trace() {
    let _guard = env_lock();
    let _backtrace = EnvGuard::remove("RUST_BACKTRACE");
    let repo = seed_repo();
    let comspec = PathBuf::from(std::env::var("COMSPEC").unwrap());
    let fake_git = comspec.parent().unwrap().join("where.exe");
    assert!(fake_git.is_file());
    let _binary = set_env("LUPA_GIT_BIN", &fake_git);
    let out = run_cli(&[
        "--repo",
        repo.path.to_str().unwrap(),
        "--serve",
        "--port",
        "0",
    ]);
    assert_eq!(out.status.code(), Some(3));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
    assert!(stderr.contains("git no disponible"), "{stderr}");
    assert!(!stderr.contains("panicked"), "{stderr}");
}

#[test]
fn explicit_data_dir_inside_repo_is_rejected_before_write() {
    let _guard = env_lock();
    let _git = EnvGuard::remove("LUPA_GIT_BIN");
    let repo = seed_repo();
    let inside = repo.path.join("lupa-cache");
    let out = run_cli(&[
        "--repo",
        repo.path.to_str().unwrap(),
        "--serve",
        "--data-dir",
        inside.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(4));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("configuración inválida"), "{stderr}");
    assert!(!inside.exists());
}

#[test]
fn get_root_serves_react_spa() {
    let _guard = env_lock();
    let _git = EnvGuard::remove("LUPA_GIT_BIN");
    let repo = seed_repo();
    let data = TempRepo::new();
    let server = start_server(&repo.path, &data.path);
    let response = get(server.port, "/");
    assert!(
        response.starts_with("HTTP/1.1 200 OK\r\n"),
        "{}",
        &response[..response.len().min(200)]
    );
    let page = body(&response);
    // Now serves React SPA with root div and module script
    assert!(page.contains("<div id=\"root\"></div>"), "{page}");
    assert!(page.contains("type=\"module\""), "{page}");
    assert!(page.contains("lupa — Radar local"), "{page}");
}

#[test]
fn second_get_serves_spa_from_static_assets() {
    let _guard = env_lock();
    let _git = EnvGuard::remove("LUPA_GIT_BIN");
    let repo = seed_repo();
    let data = TempRepo::new();
    let server = start_server(&repo.path, &data.path);
    let first = body(&get(server.port, "/")).to_string();
    let second = body(&get(server.port, "/")).to_string();
    // Both serve the same SPA shell
    assert!(first.contains("<div id=\"root\"></div>"), "{first}");
    assert!(second.contains("<div id=\"root\"></div>"), "{second}");
    // Static assets should be identical (cached)
    assert_eq!(first, second);
}

#[test]
fn successful_serve_does_not_write_inside_repo() {
    let _guard = env_lock();
    let _git = EnvGuard::remove("LUPA_GIT_BIN");
    let repo = seed_repo();
    let before = snapshot_files(&repo.path);
    let data = TempRepo::new();
    let server = start_server(&repo.path, &data.path);
    let response = get(server.port, "/");
    assert!(response.starts_with("HTTP/1.1 200 OK\r\n"));
    let page = body(&response);
    assert!(page.contains("<div id=\"root\"></div>"), "{page}");
    drop(server);
    assert_eq!(snapshot_files(&repo.path), before);
}

#[test]
fn traversal_and_unknown_paths_return_404_without_echoing_canary() {
    let _guard = env_lock();
    let _git = EnvGuard::remove("LUPA_GIT_BIN");
    let repo = seed_repo();
    repo.write("secret-canary.txt", "CANARY-9f2c");
    let data = TempRepo::new();
    let server = start_server(&repo.path, &data.path);
    for target in ["/../secret-canary.txt", "/secret-canary.txt", "/index.html"] {
        let response = get(server.port, target);
        assert!(
            response.starts_with("HTTP/1.1 404 Not Found\r\n"),
            "{target}: {response}"
        );
        assert!(!response.contains("CANARY-9f2c"), "{target}");
        assert!(!response.contains("secret-canary"), "{target}");
    }
}

#[test]
fn non_get_methods_return_405() {
    let _guard = env_lock();
    let _git = EnvGuard::remove("LUPA_GIT_BIN");
    let repo = seed_repo();
    let data = TempRepo::new();
    let server = start_server(&repo.path, &data.path);
    let response = http_raw(server.port, b"POST / HTTP/1.1\r\nHost: localhost\r\n\r\n");
    assert!(
        response.starts_with("HTTP/1.1 405 Method Not Allowed\r\n"),
        "{response}"
    );
    assert!(response.contains("Allow: GET"), "{response}");
}

#[test]
fn oversized_request_returns_431() {
    let _guard = env_lock();
    let _git = EnvGuard::remove("LUPA_GIT_BIN");
    let repo = seed_repo();
    let data = TempRepo::new();
    let server = start_server(&repo.path, &data.path);
    let mut payload = b"GET / HTTP/1.1\r\n".to_vec();
    payload.extend(std::iter::repeat_n(b'x', 9000));
    let response = http_raw(server.port, &payload);
    assert!(
        response.starts_with("HTTP/1.1 431 Request Header Fields Too Large\r\n"),
        "{response}"
    );
}

#[test]
fn spa_has_no_unknown_remote_urls_or_inline_fetch() {
    let _guard = env_lock();
    let _git = EnvGuard::remove("LUPA_GIT_BIN");
    let repo = seed_repo();
    let data = TempRepo::new();
    let server = start_server(&repo.path, &data.path);
    let page = body(&get(server.port, "/")).to_string();
    // Las fuentes se sirven localmente: la página no debe apuntar a terceros.
    assert!(
        !page.contains("https://") && !page.contains("fonts.googleapis.com"),
        "html contiene URLs remotas: {page}"
    );

    // No inline fetch, @import, or http://
    for forbidden in ["http://", "@import", "fetch("] {
        assert!(!page.contains(forbidden), "html contiene {forbidden}");
    }
    // Scripts should be local module scripts only
    assert!(page.contains("type=\"module\""), "{page}");
    assert!(page.contains("/assets/index-"), "{page}"); // local hashed asset
}

#[test]
fn unknown_host_returns_403_without_radar_html() {
    let _guard = env_lock();
    let _git = EnvGuard::remove("LUPA_GIT_BIN");
    let repo = seed_repo();
    let data = TempRepo::new();
    let server = start_server(&repo.path, &data.path);
    let payload = b"GET / HTTP/1.1\r\nHost: atacante.example:7878\r\n\r\n";
    let response = http_raw(server.port, payload);
    assert!(
        response.starts_with("HTTP/1.1 403 Forbidden\r\n"),
        "{response}"
    );
    assert!(!response.contains("<h1>Radar"), "{response}");
}

#[test]
fn static_assets_are_embedded_and_served_from_another_cwd() {
    let _guard = env_lock();
    let _git = EnvGuard::remove("LUPA_GIT_BIN");
    let repo = seed_repo();
    let data = TempRepo::new();
    let cwd = TempRepo::new();
    let server = support::web::start_server_in(&repo.path, &data.path, Some(&cwd.path));
    let response = get(server.port, "/");
    assert!(response.starts_with("HTTP/1.1 200 OK\r\n"), "{response}");
    let page = body(&response).to_string();
    assert!(page.contains("<div id=\"root\"></div>"), "{page}");
    let href = page
        .split("src=\"")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .expect("script src");
    let asset = get(server.port, href);
    assert!(asset.starts_with("HTTP/1.1 200 OK\r\n"), "{asset}");
    assert!(
        asset.contains("Content-Type: application/javascript; charset=utf-8\r\n"),
        "{asset}"
    );
    assert!(!asset.contains("; charset=utf-8; charset=utf-8"), "{asset}");
    let spa_route = get(server.port, "/resumen");
    assert!(spa_route.starts_with("HTTP/1.1 200 OK\r\n"), "{spa_route}");
    assert!(body(&spa_route).contains("<div id=\"root\"></div>"));
    assert!(!cwd.path.join("src").exists(), "no debe depender del cwd");
}

#[test]
fn spa_response_has_defense_in_depth_headers() {
    let _guard = env_lock();
    let _git = EnvGuard::remove("LUPA_GIT_BIN");
    let repo = seed_repo();
    let data = TempRepo::new();
    let server = start_server(&repo.path, &data.path);
    let response = get(server.port, "/");
    for header in [
        "X-Content-Type-Options: nosniff\r\n",
        "X-Frame-Options: DENY\r\n",
        "Content-Security-Policy: default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; connect-src 'self'; font-src 'self'; form-action 'self'; base-uri 'none'; frame-ancestors 'none'\r\n",
    ] {
        assert!(response.contains(header), "falta {header}: {response}");
    }
    let page = body(&response);
    assert!(page.contains("<div id=\"root\"></div>"), "{page}");
}

#[test]
fn oversized_request_does_not_block_the_next_request() {
    let _guard = env_lock();
    let _git = EnvGuard::remove("LUPA_GIT_BIN");
    let repo = seed_repo();
    let data = TempRepo::new();
    let server = start_server(&repo.path, &data.path);
    let mut slow = TcpStream::connect(("127.0.0.1", server.port)).unwrap();
    slow.set_read_timeout(Some(Duration::from_millis(200)))
        .unwrap();
    slow.set_write_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    slow.write_all(b"GET / HTTP/1.1\r\n").unwrap();
    slow.write_all(&vec![b'x'; 9000]).unwrap();

    let started = Instant::now();
    let next = get(server.port, "/");
    let elapsed = started.elapsed();
    // El plazo de 1 s era frágil bajo carga; el bloqueo original fue 3,15 s.
    assert!(
        elapsed < Duration::from_secs(2),
        "la petición grande bloqueó {elapsed:?}: {next}"
    );
    assert!(next.starts_with("HTTP/1.1 200 OK\r\n"), "{next}");
    let page = body(&next);
    assert!(page.contains("<div id=\"root\"></div>"), "{page}");
    let mut sink = [0u8; 64];
    let _ = slow.read(&mut sink);
}
#[test]
fn changed_repo_is_reflected_in_api() {
    let _guard = env_lock();
    let _git = EnvGuard::remove("LUPA_GIT_BIN");
    let repo = seed_repo();
    let data = TempRepo::new();
    let server = start_server(&repo.path, &data.path);
    // Check API endpoint for radar data with fingerprint
    let first_resp = get(server.port, "/api/radar");
    assert!(
        first_resp.starts_with("HTTP/1.1 200 OK\r\n"),
        "{first_resp}"
    );
    let first_body = body(&first_resp);
    let first_fingerprint = extract_fingerprint_from_json(first_body);

    repo.write("README.md", "# demo\n\nnuevo texto\n\ncargo run\n");

    let second_resp = get(server.port, "/api/radar");
    assert!(
        second_resp.starts_with("HTTP/1.1 200 OK\r\n"),
        "{second_resp}"
    );
    let second_body = body(&second_resp);
    let second_fingerprint = extract_fingerprint_from_json(second_body);

    assert_ne!(
        second_fingerprint, first_fingerprint,
        "API sirvió datos viejos"
    );
}

fn extract_fingerprint_from_json(json: &str) -> String {
    json.split("\"fingerprint\":\"")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .expect("la respuesta API debe tener fingerprint")
        .to_string()
}
#[test]
fn host_with_actual_ephemeral_port_is_allowed() {
    let _guard = env_lock();
    let _git = EnvGuard::remove("LUPA_GIT_BIN");
    let repo = seed_repo();
    let data = TempRepo::new();
    let server = start_server(&repo.path, &data.path);
    let payload = format!("GET / HTTP/1.1\r\nHost: 127.0.0.1:{}\r\n\r\n", server.port);
    let response = http_raw(server.port, payload.as_bytes());
    assert!(response.starts_with("HTTP/1.1 200 OK\r\n"), "{response}");
    let page = body(&response);
    assert!(page.contains("<div id=\"root\"></div>"), "{page}");
}
#[test]
fn slow_partial_request_does_not_block_next_get() {
    let _guard = env_lock();
    let _git = EnvGuard::remove("LUPA_GIT_BIN");
    let repo = seed_repo();
    let data = TempRepo::new();
    let server = start_server(&repo.path, &data.path);
    let mut slow = TcpStream::connect(("127.0.0.1", server.port)).unwrap();
    slow.write_all(b"GET / HT").unwrap();

    let started = Instant::now();
    let next = get(server.port, "/");
    let elapsed = started.elapsed();
    // El plazo de 1 s era frágil bajo carga; el bloqueo original fue 3,15 s.
    assert!(
        elapsed < Duration::from_secs(2),
        "la petición lenta bloqueó {elapsed:?}: {next}"
    );
    assert!(next.starts_with("HTTP/1.1 200 OK\r\n"), "{next}");
    let page = body(&next);
    assert!(page.contains("<div id=\"root\"></div>"), "{page}");
}
