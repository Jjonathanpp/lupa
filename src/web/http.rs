use std::str;

pub const MAX_REQUEST_BYTES: usize = 8192;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub method: String,
    pub target: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestError {
    Malformed,
    MethodNotAllowed,
    NotFound,
    TooLarge,
    Forbidden,
}

/// Acepta solo Host local: evita que una página remota alcance el servidor por rebinding.
pub fn host_is_allowed(bytes: &[u8], port: u16) -> bool {
    let Ok(text) = str::from_utf8(bytes) else {
        return false;
    };
    let allowed = [
        "localhost".to_string(),
        "127.0.0.1".to_string(),
        format!("localhost:{port}"),
        format!("127.0.0.1:{port}"),
    ];
    let header = text.split("\r\n\r\n").next().unwrap_or("");
    let mut seen = false;
    for line in header.split("\r\n").skip(1) {
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        if !name.eq_ignore_ascii_case("host") {
            continue;
        }
        if seen {
            return false;
        }
        seen = true;
        if !allowed.iter().any(|item| item == value.trim()) {
            return false;
        }
    }
    seen
}

/// Acepta solo GET / con HTTP/1.0 o 1.1. Nunca interpreta la ruta como archivo.
pub fn parse_request(bytes: &[u8]) -> Result<Request, RequestError> {
    if bytes.len() > MAX_REQUEST_BYTES {
        return Err(RequestError::TooLarge);
    }
    let text = str::from_utf8(bytes).map_err(|_| RequestError::Malformed)?;
    if !text.contains("\r\n\r\n") {
        return Err(RequestError::Malformed);
    }
    let first = text.split("\r\n").next().ok_or(RequestError::Malformed)?;
    if first.contains('\n') || first.contains('\r') {
        return Err(RequestError::Malformed);
    }
    let mut parts = first.split_whitespace();
    let method = parts.next().ok_or(RequestError::Malformed)?;
    let target = parts.next().ok_or(RequestError::Malformed)?;
    let version = parts.next().ok_or(RequestError::Malformed)?;
    if version != "HTTP/1.1" && version != "HTTP/1.0" {
        return Err(RequestError::Malformed);
    }
    if parts.next().is_some() {
        return Err(RequestError::Malformed);
    }
    if method != "GET" {
        return Err(RequestError::MethodNotAllowed);
    }
    if target != "/" {
        return Err(RequestError::NotFound);
    }
    Ok(Request {
        method: method.to_string(),
        target: target.to_string(),
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    pub status: u16,
    pub reason: &'static str,
    pub content_type: &'static str,
    pub extra_header: &'static str,
    pub body: Vec<u8>,
}

impl Response {
    pub fn text(status: u16, reason: &'static str, body: &str) -> Self {
        Self {
            status,
            reason,
            content_type: "text/plain",
            extra_header: "",
            body: body.as_bytes().to_vec(),
        }
    }

    pub fn html(body: String) -> Self {
        Self {
            status: 200,
            reason: "OK",
            content_type: "text/html",
            extra_header: "",
            body: body.into_bytes(),
        }
    }

    pub fn serialize(&self) -> Vec<u8> {
        let head = format!(
            "HTTP/1.1 {} {}\r\nContent-Type: {}; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\nX-Content-Type-Options: nosniff\r\nX-Frame-Options: DENY\r\nContent-Security-Policy: default-src 'none'; style-src 'unsafe-inline'; base-uri 'none'; frame-ancestors 'none'\r\n{}\r\n",
            self.status,
            self.reason,
            self.content_type,
            self.body.len(),
            self.extra_header
        );
        let mut bytes = head.into_bytes();
        bytes.extend_from_slice(&self.body);
        bytes
    }
}

pub fn request_error_response(error: RequestError) -> Response {
    match error {
        RequestError::Malformed => Response::text(400, "Bad Request", "bad request\n"),
        RequestError::MethodNotAllowed => {
            let mut response = Response::text(405, "Method Not Allowed", "method not allowed\n");
            response.extra_header = "Allow: GET\r\n";
            response
        }
        RequestError::NotFound => Response::text(404, "Not Found", "not found\n"),
        RequestError::TooLarge => Response::text(
            431,
            "Request Header Fields Too Large",
            "request too large\n",
        ),
        RequestError::Forbidden => Response::text(403, "Forbidden", "forbidden\n"),
    }
}

#[cfg(test)]
mod tests {
    use super::{host_is_allowed, parse_request, request_error_response, RequestError};

    #[test]
    fn response_has_exact_content_length() {
        let response = request_error_response(RequestError::NotFound);
        let bytes = response.serialize();
        let text = String::from_utf8(bytes).unwrap();
        assert!(text.contains("Content-Length: 10\r\n"), "{text}");
        assert!(text.ends_with("not found\n"));
    }

    #[test]
    fn method_not_allowed_offers_get() {
        let response = request_error_response(RequestError::MethodNotAllowed);
        let text = String::from_utf8(response.serialize()).unwrap();
        assert!(text.contains("Allow: GET\r\n"), "{text}");
    }

    #[test]
    fn host_allows_only_loopback() {
        assert!(host_is_allowed(
            b"GET / HTTP/1.1\r\nHost: localhost\r\n\r\n",
            7878
        ));
        assert!(host_is_allowed(
            b"GET / HTTP/1.1\r\nHost: 127.0.0.1:7878\r\n\r\n",
            7878
        ));
        assert!(!host_is_allowed(
            b"GET / HTTP/1.1\r\nHost: atacante.example:7878\r\n\r\n",
            7878
        ));
    }

    #[test]
    fn parse_request_rejects_lf_only_request_line() {
        assert_eq!(
            parse_request(b"GET / HTTP/1.1\nHost: localhost\r\n\r\n"),
            Err(RequestError::Malformed)
        );
    }

    #[test]
    fn host_ignores_lines_after_header_end() {
        assert!(!host_is_allowed(
            b"GET / HTTP/1.1\r\n\r\nHost: localhost\r\n",
            7878
        ));
    }

    #[test]
    fn parse_request_rejects_lf_in_request_line() {
        assert_eq!(
            parse_request(b"GET / HTTP/1.1\n\r\n\r\nHost: localhost\r\n"),
            Err(RequestError::Malformed)
        );
    }
}
