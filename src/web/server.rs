use crate::errors::{LupaError, Result};
use crate::git::GitProvider;
use crate::web::api::api_respond;
use crate::web::app::respond;
use crate::web::config::WebConfig;
use crate::web::http::{
    header_end, host_is_allowed, parse_request, request_error_response, RequestError,
    MAX_BODY_BYTES, MAX_REQUEST_BYTES,
};
use std::fs;
use std::io::{self, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::path::Path;
use std::time::{Duration, Instant};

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
            // API routes take precedence
            if request.path.starts_with("/api/") {
                api_respond(&request, config, git)
            } else {
                // Serve static files or SPA fallback
                serve_static_or_spa(&request, config)
            }
        }
        Ok(_) => request_error_response(RequestError::Forbidden),
        Err(error) => request_error_response(error),
    };
    stream.write_all(&response.serialize())?;
    stream.flush()?;
    stream.shutdown(Shutdown::Write)?;
    Ok(())
}

fn serve_static_or_spa(
    request: &crate::web::http::Request,
    config: &WebConfig,
) -> crate::web::http::Response {
    use crate::web::http::Response;

    // Try to serve static file from the built React app
    let static_dir = Path::new("src/web/static");
    let path = if request.path == "/" {
        "index.html"
    } else {
        request.path.trim_start_matches('/')
    };

    let file_path = static_dir.join(path);

    // Security: prevent directory traversal
    let canonical_static = static_dir
        .canonicalize()
        .unwrap_or_else(|_| static_dir.to_path_buf());
    let canonical_file = file_path
        .canonicalize()
        .unwrap_or_else(|_| file_path.clone());

    if canonical_file.starts_with(&canonical_static) && file_path.is_file() {
        // Determine content type
        let content_type = mime_type_from_path(&file_path);
        let content = fs::read(&file_path).unwrap_or_default();
        return Response::raw(200, content_type, content);
    }

    // SPA fallback: serve index.html for client-side routing
    let index_path = static_dir.join("index.html");
    if index_path.is_file() {
        let content = fs::read(&index_path).unwrap_or_default();
        return Response::html(String::from_utf8_lossy(&content).to_string());
    }

    // Fallback to legacy HTML rendering if static files not built
    respond(
        request,
        config,
        &crate::git::GitProvider::new(&config.repo).unwrap(),
    )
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
