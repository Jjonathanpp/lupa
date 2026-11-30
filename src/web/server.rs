use crate::cache;
use crate::domain::RadarCard;
use crate::errors::{LupaError, Result};
use crate::git::GitProvider;
use crate::radar;
use crate::web::config::WebConfig;
use crate::web::html::render_card;
use crate::web::http::{
    host_is_allowed, parse_request, request_error_response, RequestError, Response,
    MAX_REQUEST_BYTES,
};
use crate::web::status::{fixed_error_body, reason_for, status_for};
use std::io::{self, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::time::{Duration, Instant};

/// Escucha solo en loopback. El error de puerto se reporta antes de aceptar
/// conexiones y nunca se imprimen datos del repo.
pub fn serve(config: &WebConfig, git: &GitProvider) -> Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", config.port)).map_err(|error| {
        LupaError::InvalidConfig(format!("no se pudo abrir el puerto: {error}"))
    })?;
    let port = listener.local_addr()?.port();
    println!("listening on 127.0.0.1:{port}");
    let _ = io::stdout().flush();

    let mut cached: Option<RadarCard> = None;
    for incoming in listener.incoming() {
        let Ok(mut stream) = incoming else {
            continue;
        };
        let _ = handle_client(&mut stream, config, git, &mut cached);
    }
    Ok(())
}

fn handle_client(
    stream: &mut TcpStream,
    config: &WebConfig,
    git: &GitProvider,
    cached: &mut Option<RadarCard>,
) -> Result<()> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));

    let bytes = read_request(stream)?;
    let response = match parse_request(&bytes) {
        Ok(_) if !host_is_allowed(&bytes, config.port) => {
            request_error_response(RequestError::Forbidden)
        }
        Ok(_) => match card_response(config, git, cached) {
            Ok(card) => Response::html(render_card(&card)),
            Err(error) => error_response(&error),
        },
        Err(error) => request_error_response(error),
    };
    stream.write_all(&response.serialize())?;
    stream.flush()?;
    let _ = stream.shutdown(Shutdown::Write);
    Ok(())
}

fn read_request(stream: &mut TcpStream) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    let mut chunk = [0u8; 1024];
    loop {
        let read = match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(count) => count,
            Err(_) => break,
        };
        bytes.extend_from_slice(&chunk[..read]);
        if has_header_end(&bytes) {
            break;
        }
        if bytes.len() > MAX_REQUEST_BYTES {
            drain(stream);
            break;
        }
    }
    Ok(bytes)
}

fn has_header_end(bytes: &[u8]) -> bool {
    bytes.windows(4).any(|window| window == b"\r\n\r\n")
}

/// Descarta un poco el resto de una petición grande antes de responder. El
/// plazo es corto para que un cliente lento no bloquee la vista local.
fn drain(stream: &mut TcpStream) {
    let _ = stream.set_read_timeout(Some(Duration::from_millis(100)));
    let started = Instant::now();
    let mut chunk = [0u8; 1024];
    while started.elapsed() < Duration::from_millis(200) {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(_) => {}
            Err(_) => break,
        }
    }
}

fn card_response(
    config: &WebConfig,
    git: &GitProvider,
    cached: &mut Option<RadarCard>,
) -> Result<RadarCard> {
    let card = match cached.take() {
        Some(card) => RadarCard {
            from_cache: true,
            ..card
        },
        None => cache::load_or_build(&config.repo, git, &config.data_dir, || {
            radar::build_card(&config.repo, git)
        })?,
    };
    *cached = Some(card.clone());
    Ok(card)
}

fn error_response(error: &LupaError) -> Response {
    let status = status_for(error);
    Response::text(status, reason_for(status), fixed_error_body(error))
}

#[cfg(test)]
mod tests {
    use super::has_header_end;

    #[test]
    fn header_end_requires_crlf_crlf() {
        assert!(has_header_end(b"GET / HTTP/1.1\r\nHost: x\r\n\r\n"));
        assert!(!has_header_end(b"GET / HTTP/1.1\n\n"));
    }
}
