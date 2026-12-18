use crate::errors::{LupaError, Result};
use crate::git::GitProvider;
use crate::web::api::{api_request_error_response, api_respond};
use crate::web::config::WebConfig;
use crate::web::http::{
    header_end, host_is_allowed, parse_request, request_error_response, Request, RequestError,
    Response, MAX_BODY_BYTES, MAX_REQUEST_BYTES,
};
use std::io::{self, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::path::Path;
use std::time::{Duration, Instant};

mod assets {
    include!(concat!(env!("OUT_DIR"), "/static_assets.rs"));
}

/// Escucha solo en loopback. El error de puerto se reporta antes de aceptar
/// conexiones y nunca se imprimen datos del repo.
pub fn serve(config: &WebConfig, git: &GitProvider) -> Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", config.port)).map_err(|error| {
        LupaError::InvalidConfig(format!("no se pudo abrir el puerto: {error}"))
    })?;
    let port = listener.local_addr()?.port();
    let mut stdout = io::stdout();
    writeln!(stdout, "listening on 127.0.0.1:{port}")?;
    stdout.flush()?;

    for incoming in listener.incoming() {
        let mut stream = incoming?;
        if handle_client(&mut stream, config, git, port).is_err() {
            // Mensaje fijo: nunca repetimos rutas ni detalles del repo.
            eprintln!("error al atender la conexión");
        }
    }
    Ok(())
}

fn handle_client(
    stream: &mut TcpStream,
    config: &WebConfig,
    git: &GitProvider,
    port: u16,
) -> Result<()> {
    stream.set_read_timeout(Some(Duration::from_millis(100)))?;
    stream.set_write_timeout(Some(Duration::from_secs(2)))?;

    let bytes = read_request(stream)?;
    let response = match parse_request(&bytes) {
        Ok(request) if host_is_allowed(&bytes, port) => {
            if request.path.starts_with("/api/") {
                api_respond(&request, config, git)
            } else {
                serve_static_or_spa(&request)
            }
        }
        Ok(_) => request_error_response(RequestError::Forbidden),
        Err(error) => request_path(&bytes)
            .as_deref()
            .and_then(|path| api_request_error_response(error, path))
            .unwrap_or_else(|| request_error_response(error)),
    };
    stream.write_all(&response.serialize())?;
    stream.flush()?;
    stream.shutdown(Shutdown::Write)?;
    Ok(())
}

/// Extrae la ruta de la línea de petición aunque el resto sea inválido.
fn request_path(bytes: &[u8]) -> Option<String> {
    let line = bytes.split(|byte| *byte == b'\n').next()?;
    let line = std::str::from_utf8(line).ok()?.trim_end_matches('\r');
    let target = line.split_whitespace().nth(1)?;
    let path = target.split('?').next().unwrap_or(target);
    Some(path.to_string())
}

fn embedded_asset(relative: &str) -> Option<(&'static str, &'static [u8])> {
    assets::STATIC_FILES
        .iter()
        .find(|(name, _)| *name == relative)
        .map(|(name, bytes)| (mime_type_from_path(Path::new(name)), *bytes))
}

/// Sirve la SPA compilada y embebida en el binario. Las rutas de cliente
/// reciben index.html; cualquier otro activo debe existir en la tabla.
fn serve_static_or_spa(request: &Request) -> Response {
    const SPA_ROUTES: [&str; 4] = ["/", "/historial", "/resumen", "/explicar"];
    if SPA_ROUTES.contains(&request.path.as_str()) {
        return match embedded_asset("index.html") {
            Some((content_type, bytes)) => Response::raw(200, content_type, bytes.to_vec()),
            None => Response::text(404, "Not Found", "not found\n"),
        };
    }
    let relative = request.path.trim_start_matches('/');
    match embedded_asset(relative) {
        Some((content_type, bytes)) => Response::raw(200, content_type, bytes.to_vec()),
        None => Response::text(404, "Not Found", "not found\n"),
    }
}

fn mime_type_from_path(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("js") => "application/javascript; charset=utf-8",
        Some("json") => "application/json; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("ico") => "image/x-icon",
        Some("woff") => "font/woff",
        Some("woff2") => "font/woff2",
        Some("ttf") => "font/ttf",
        Some("eot") => "application/vnd.ms-fontobject",
        _ => "application/octet-stream",
    }
}

/// Lee cabeceras y, si es un POST con Content-Length válido y pequeño, el
/// cuerpo completo. Los plazos cortos evitan que un cliente lento bloquee la
/// vista local; un cuerpo mayor que el límite se corta y lo rechaza el parser.
fn read_request(stream: &mut TcpStream) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    let mut chunk = [0u8; 1024];
    let started = Instant::now();
    loop {
        if started.elapsed() >= Duration::from_millis(500) {
            break;
        }
        if bytes.len() > MAX_REQUEST_BYTES {
            drain(stream)?;
            break;
        }
        if header_end(&bytes).is_some() {
            match expected_total(&bytes) {
                Some(total) if bytes.len() < total => {}
                _ => break,
            }
        }
        let read = match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(count) => count,
            Err(_) => break,
        };
        bytes.extend_from_slice(&chunk[..read]);
    }
    Ok(bytes)
}

/// Bytes totales que debe alcanzar la petición: cabeceras más cuerpo POST.
/// Un Content-Length mayor que `MAX_BODY_BYTES` no se espera completo: el
/// parser ya puede responder 413 con solo las cabeceras.
fn expected_total(bytes: &[u8]) -> Option<usize> {
    let end = header_end(bytes)?;
    let head = std::str::from_utf8(&bytes[..end]).ok()?;
    let first = head.split("\r\n").next()?;
    let method = first.split_whitespace().next()?;
    let header_bytes = end + 4;
    if method != "POST" {
        return Some(header_bytes);
    }
    let mut length: Option<usize> = None;
    for line in head.split("\r\n").skip(1) {
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        if !name.trim().eq_ignore_ascii_case("content-length") {
            continue;
        }
        if length.is_some() {
            return None;
        }
        let value = value.trim();
        if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        length = value.parse::<usize>().ok();
    }
    let length = length?;
    if length > MAX_BODY_BYTES {
        return Some(header_bytes);
    }
    Some(header_bytes + length)
}

/// Descarta un poco el resto de una petición grande antes de responder. El
/// plazo es corto para que un cliente lento no bloquee la vista local.
fn drain(stream: &mut TcpStream) -> Result<()> {
    stream.set_read_timeout(Some(Duration::from_millis(100)))?;
    let started = Instant::now();
    let mut chunk = [0u8; 1024];
    while started.elapsed() < Duration::from_millis(200) {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(_) => {}
            Err(_) => break,
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{expected_total, header_end};

    #[test]
    fn header_end_requires_crlf_crlf() {
        let complete = b"GET / HTTP/1.1\r\nHost: x\r\n\r\n";
        assert!(header_end(complete).is_some());
        assert!(header_end(b"GET / HTTP/1.1\n\n").is_none());
    }

    #[test]
    fn expected_total_includes_valid_post_body() {
        let payload = b"POST /explicar HTTP/1.1\r\nContent-Length: 11\r\n\r\ntoken=value";
        assert_eq!(expected_total(payload), Some(payload.len()));
    }
}

#[cfg(test)]
mod in_process_tests {
    use super::*;
    use std::net::TcpListener;
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::thread::JoinHandle;

    static NEXT: AtomicUsize = AtomicUsize::new(0);

    struct Fixture {
        root: PathBuf,
        repo: PathBuf,
        data: PathBuf,
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }

    fn run_git(repo: &Path, args: &[&str]) {
        let status = Command::new("git")
            .args(args)
            .current_dir(repo)
            .env("GIT_AUTHOR_NAME", "Test")
            .env("GIT_AUTHOR_EMAIL", "test@example.com")
            .env("GIT_COMMITTER_NAME", "Test")
            .env("GIT_COMMITTER_EMAIL", "test@example.com")
            .status()
            .expect("git debe estar disponible");
        assert!(status.success(), "git {args:?} fallo");
    }

    fn fixture() -> Fixture {
        let id = NEXT.fetch_add(1, Ordering::SeqCst);
        let root = std::env::temp_dir().join(format!("lupa-web-unit-{}-{id}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let repo = root.join("repo");
        let data = root.join("data");
        std::fs::create_dir_all(&repo).unwrap();
        std::fs::create_dir_all(&data).unwrap();
        run_git(&repo, &["init", "-q"]);
        std::fs::write(
            repo.join("Cargo.toml"),
            "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nlicense = \"MIT\"\n",
        )
        .unwrap();
        std::fs::write(repo.join("README.md"), "# demo\n\ncargo run\n").unwrap();
        run_git(&repo, &["add", "."]);
        run_git(&repo, &["commit", "-q", "-m", "init"]);
        run_git(&repo, &["branch", "base"]);
        std::fs::create_dir_all(repo.join("src")).unwrap();
        std::fs::write(
            repo.join("src/lib.rs"),
            "pub fn hola() {\n    // TODO: completar\n}\n",
        )
        .unwrap();
        run_git(&repo, &["add", "."]);
        run_git(&repo, &["commit", "-q", "-m", "feat: saludo"]);
        Fixture { root, repo, data }
    }

    fn spawn_server(fixture: &Fixture, requests: usize) -> (u16, JoinHandle<()>) {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let config = WebConfig {
            repo: fixture.repo.clone(),
            port,
            data_dir: fixture.data.clone(),
        };
        let git = GitProvider::new(&fixture.repo).unwrap();
        let handle = std::thread::spawn(move || {
            for stream in listener.incoming().take(requests) {
                let mut stream = stream.unwrap();
                let _ = handle_client(&mut stream, &config, &git, port);
            }
        });
        (port, handle)
    }

    fn exchange(port: u16, payload: &str) -> String {
        let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        stream
            .set_write_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        stream.write_all(payload.as_bytes()).unwrap();
        let _ = stream.shutdown(Shutdown::Write);
        let mut bytes = Vec::new();
        stream.read_to_end(&mut bytes).unwrap();
        String::from_utf8_lossy(&bytes).into_owned()
    }

    fn get(port: u16, target: &str) -> String {
        exchange(
            port,
            &format!("GET {target} HTTP/1.1\r\nHost: localhost\r\n\r\n"),
        )
    }

    #[test]
    fn in_process_server_serves_spa_assets_and_api_json() {
        let fixture = fixture();
        let (port, handle) = spawn_server(&fixture, 15);

        let root = get(port, "/");
        assert!(root.starts_with("HTTP/1.1 200 OK\r\n"), "{root}");
        assert!(root.contains("text/html"));
        assert!(root.contains("<div id=\"root\"></div>"));

        let history = get(port, "/historial");
        assert!(history.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(history.contains("<div id=\"root\"></div>"));

        let asset = assets::STATIC_FILES
            .iter()
            .find(|(name, _)| name.ends_with(".js"))
            .map(|(name, _)| *name)
            .expect("build debe embeber al menos un JS");
        let asset_response = get(port, &format!("/{asset}"));
        assert!(asset_response.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(asset_response.contains("application/javascript"));

        let index_html = get(port, "/index.html");
        assert!(index_html.starts_with("HTTP/1.1 404 Not Found\r\n"));

        let missing_asset = get(port, "/assets/no-existe.js");
        assert!(missing_asset.starts_with("HTTP/1.1 404 Not Found\r\n"));

        let missing = get(port, "/no-existe");
        assert!(missing.starts_with("HTTP/1.1 404 Not Found\r\n"));

        let health = get(port, "/api/health");
        assert!(health.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(health.contains("\"status\":\"ok\""));

        let radar = get(port, "/api/radar");
        assert!(radar.starts_with("HTTP/1.1 200 OK\r\n"), "{radar}");
        assert!(radar.contains("\"fingerprint\""));

        let ledger = get(port, "/api/history");
        assert!(ledger.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(ledger.contains("\"entries\":[]"));

        let unknown_api = get(port, "/api/no-existe");
        assert!(unknown_api.starts_with("HTTP/1.1 404 Not Found\r\n"));

        let post_radar = exchange(
            port,
            "POST /api/radar HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: 2\r\n\r\n{}",
        );
        assert!(post_radar.starts_with("HTTP/1.1 405 Method Not Allowed\r\n"));
        assert!(post_radar.contains("Allow: GET\r\n"));

        let get_summary = get(port, "/api/summary");
        assert!(get_summary.starts_with("HTTP/1.1 405 Method Not Allowed\r\n"));
        assert!(get_summary.contains("Allow: POST\r\n"));

        let preview = get(port, "/api/explain");
        assert!(preview.starts_with("HTTP/1.1 200 OK\r\n"), "{preview}");
        assert!(preview.contains("\"token\""));
        assert!(preview.contains("\"dossier\""));

        let no_consent_body =
            "{\"token\":\"0000000000000000000000000000000000000000000000000000000000000000\",\"fingerprint\":\"0000000000000000000000000000000000000000000000000000000000000000\"}";
        let no_consent = exchange(
            port,
            &format!(
                "POST /api/explain HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
                no_consent_body.len(),
                no_consent_body
            ),
        );
        assert!(
            no_consent.starts_with("HTTP/1.1 400 Bad Request\r\n"),
            "{no_consent}"
        );

        let summary_body = "{\"from\":\"base\",\"to\":\"HEAD\"}";
        let summary = exchange(
            port,
            &format!(
                "POST /api/summary HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
                summary_body.len(),
                summary_body
            ),
        );
        assert!(summary.starts_with("HTTP/1.1 200 OK\r\n"), "{summary}");
        assert!(summary.contains("## Resumen"));

        handle.join().unwrap();
    }

    #[test]
    fn in_process_server_rejects_bad_hosts_and_malformed_requests() {
        let fixture = fixture();
        let (port, handle) = spawn_server(&fixture, 7);

        let bad_host = exchange(
            port,
            "GET /api/health HTTP/1.1\r\nHost: evil.example\r\n\r\n",
        );
        assert!(
            bad_host.starts_with("HTTP/1.1 403 Forbidden\r\n"),
            "{bad_host}"
        );

        let no_host = exchange(port, "GET /api/health HTTP/1.1\r\n\r\n");
        assert!(
            no_host.starts_with("HTTP/1.1 403 Forbidden\r\n"),
            "{no_host}"
        );

        let malformed = exchange(port, "basura\r\n\r\n");
        assert!(
            malformed.starts_with("HTTP/1.1 400 Bad Request\r\n"),
            "{malformed}"
        );

        let malformed_api = exchange(port, "GET /api/radar VERSION\r\n\r\n");
        assert!(
            malformed_api.starts_with("HTTP/1.1 400 Bad Request\r\n"),
            "{malformed_api}"
        );
        assert!(malformed_api.contains("application/json"));

        let wrong_type = exchange(
            port,
            "POST /api/summary HTTP/1.1\r\nHost: localhost\r\nContent-Type: text/plain\r\nContent-Length: 2\r\n\r\n{}",
        );
        assert!(wrong_type.starts_with("HTTP/1.1 415"), "{wrong_type}");

        let too_large = exchange(
            port,
            "POST /api/summary HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: 999999\r\n\r\n{}",
        );
        assert!(too_large.starts_with("HTTP/1.1 413"), "{too_large}");

        let huge_headers = format!(
            "GET / HTTP/1.1\r\nHost: localhost\r\nX-Pad: {}\r\n\r\n",
            "a".repeat(super::MAX_REQUEST_BYTES + 10)
        );
        let too_long = exchange(port, &huge_headers);
        assert!(too_long.starts_with("HTTP/1.1 431"), "{too_long}");

        handle.join().unwrap();
    }
}
