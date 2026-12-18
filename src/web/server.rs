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
