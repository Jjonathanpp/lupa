use std::str;

pub const MAX_REQUEST_BYTES: usize = 8192;
pub const MAX_BODY_BYTES: usize = 4096;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub method: String,
    pub target: String,
    pub path: String,
    pub query: Vec<(String, String)>,
    pub form: Vec<(String, String)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestError {
    Malformed,
    MethodNotAllowed,
    NotFound,
    TooLarge,
    PayloadTooLarge,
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

/// Posición del inicio de la línea en blanco que separa cabeceras y cuerpo.
/// Los límites del servidor se miden en bytes y nunca interpretan la ruta como archivo.
pub fn header_end(bytes: &[u8]) -> Option<usize> {
    bytes.windows(4).position(|window| window == b"\r\n\r\n")
}

fn known_path(path: &str) -> bool {
    matches!(path, "/" | "/historial" | "/resumen" | "/explicar")
        || path.starts_with("/api/")
        || path.starts_with("/assets/")
}

/// Acepta solo las rutas fijas de la web local con GET, y POST /explicar.
/// Nunca interpreta la ruta como archivo ni acepta métodos ajenos.
pub fn parse_request(bytes: &[u8]) -> Result<Request, RequestError> {
    let Some(end) = header_end(bytes) else {
        return if bytes.len() > MAX_REQUEST_BYTES {
            Err(RequestError::TooLarge)
        } else {
            Err(RequestError::Malformed)
        };
    };
    if end > MAX_REQUEST_BYTES {
        return Err(RequestError::TooLarge);
    }
    let text = str::from_utf8(&bytes[..end]).map_err(|_| RequestError::Malformed)?;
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

    let (path, raw_query) = match target.split_once('?') {
        Some((path, query)) => (path, Some(query)),
        None => (target, None),
    };
    if !known_path(path) {
        return Err(RequestError::NotFound);
    }
    let is_api = path.starts_with("/api/");
    let is_legacy_post = path == "/explicar" || path == "/api/explain";
    if method != "GET" && !(method == "POST" && (is_legacy_post || is_api)) {
        return Err(RequestError::MethodNotAllowed);
    }

    let query = match raw_query {
        Some(raw) if !raw.is_empty() => parse_pairs(raw)?,
        _ => Vec::new(),
    };

    let mut form = Vec::new();
    if method == "POST" {
        let headers = parse_headers(text);
        let content_type = header_value(&headers, "content-type").unwrap_or("");
        let media_type = content_type
            .split(';')
            .next()
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();

        // Allow JSON for API routes
        let is_api = path.starts_with("/api/");
        if !is_api && media_type != "application/x-www-form-urlencoded" {
            return Err(RequestError::Malformed);
        }
        if is_api && media_type != "application/json" {
            return Err(RequestError::Malformed);
        }

        let length = match header_value(&headers, "content-length") {
            Some(value) => parse_content_length(value)?,
            None => return Err(RequestError::Malformed),
        };
        if length > MAX_BODY_BYTES {
            return Err(RequestError::PayloadTooLarge);
        }
        let body = &bytes[end + 4..];
        if body.len() != length {
            return Err(RequestError::Malformed);
        }
        let body_text = str::from_utf8(body).map_err(|_| RequestError::Malformed)?;
        if is_api {
            // For JSON, parse as key-value pairs from the JSON object
            // Simple parsing for our use case
            form = parse_json_pairs(body_text)?;
        } else {
            form = parse_pairs(body_text)?;
        }
    }

    Ok(Request {
        method: method.to_string(),
        target: target.to_string(),
        path: path.to_string(),
        query,
        form,
    })
}

fn parse_headers(text: &str) -> Vec<(&str, &str)> {
    text.split("\r\n")
        .skip(1)
        .filter_map(|line| line.split_once(':'))
        .map(|(name, value)| (name.trim(), value.trim()))
        .collect()
}

fn header_value<'a>(headers: &'a [(&'a str, &'a str)], key: &str) -> Option<&'a str> {
    let mut found = None;
    for (name, value) in headers {
        if name.eq_ignore_ascii_case(key) {
            if found.is_some() {
                return None;
            }
            found = Some(*value);
        }
    }
    found
}

fn parse_content_length(value: &str) -> Result<usize, RequestError> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(RequestError::Malformed);
    }
    value.parse::<usize>().map_err(|_| RequestError::Malformed)
}

/// Decodifica pares `clave=valor` de query o formulario urlencoded.
/// Rechaza percent-encoding inválido, UTF-8 inválido y claves duplicadas.
pub fn parse_pairs(raw: &str) -> Result<Vec<(String, String)>, RequestError> {
    let mut pairs = Vec::new();
    for field in raw.split('&') {
        if field.is_empty() {
            continue;
        }
        let (raw_key, raw_value) = match field.split_once('=') {
            Some((key, value)) => (key, value),
            None => (field, ""),
        };
        let key = decode_component(raw_key).ok_or(RequestError::Malformed)?;
        let value = decode_component(raw_value).ok_or(RequestError::Malformed)?;
        if pairs.iter().any(|(existing, _)| existing == &key) {
            return Err(RequestError::Malformed);
        }
        pairs.push((key, value));
    }
    Ok(pairs)
}

/// Parsea un objeto JSON simple como pares clave-valor para formularios API.
/// Solo soporta valores string, number, boolean (como string).
fn parse_json_pairs(raw: &str) -> Result<Vec<(String, String)>, RequestError> {
    let raw = raw.trim();
    if !raw.starts_with('{') || !raw.ends_with('}') {
        return Err(RequestError::Malformed);
    }
    let inner = &raw[1..raw.len() - 1];
    let mut pairs = Vec::new();
    let mut key = String::new();
    let mut value = String::new();
    let mut in_key = true;
    let mut in_string = false;
    let mut escape = false;

    for ch in inner.chars() {
        match ch {
            '"' if !escape => {
                in_string = !in_string;
            }
            ':' if !in_string && in_key => {
                in_key = false;
            }
            ',' if !in_string => {
                let k = key.trim().trim_matches('"');
                let v = value.trim().trim_matches('"');
                pairs.push((k.to_string(), v.to_string()));
                key.clear();
                value.clear();
                in_key = true;
            }
            '\\' if in_string => {
                escape = true;
                if in_key {
                    key.push(ch);
                } else {
                    value.push(ch);
                }
            }
            _ => {
                escape = false;
                if in_key {
                    key.push(ch);
                } else {
                    value.push(ch);
                }
            }
        }
    }
    // Last pair
    if !key.is_empty() || !value.is_empty() {
        let k = key.trim().trim_matches('"');
        let v = value.trim().trim_matches('"');
        pairs.push((k.to_string(), v.to_string()));
    }
    Ok(pairs)
}

fn decode_component(raw: &str) -> Option<String> {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'+' => {
                out.push(b' ');
                index += 1;
            }
            b'%' => {
                if index + 2 >= bytes.len() {
                    return None;
                }
                let high = hex_value(bytes[index + 1])?;
                let low = hex_value(bytes[index + 2])?;
                out.push((high << 4) | low);
                index += 3;
            }
            byte => {
                out.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8(out).ok()
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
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

    pub fn html_status(status: u16, body: String) -> Self {
        Self {
            status,
            reason: crate::web::status::reason_for(status),
            content_type: "text/html",
            extra_header: "",
            body: body.into_bytes(),
        }
    }

    pub fn raw(status: u16, content_type: &'static str, body: Vec<u8>) -> Self {
        let reason = crate::web::status::reason_for(status);
        Self {
            status,
            reason,
            content_type,
            extra_header: "",
            body,
        }
    }

    pub fn json<T: serde::Serialize>(status: u16, value: &T) -> Self {
        let body = serde_json::to_vec(value).unwrap_or_default();
        let reason = crate::web::status::reason_for(status);
        Self {
            status,
            reason,
            content_type: "application/json",
            extra_header: "",
            body,
        }
    }

    pub fn serialize(&self) -> Vec<u8> {
        let head = format!(
            "HTTP/1.1 {} {}\r\nContent-Type: {}; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\nX-Content-Type-Options: nosniff\r\nX-Frame-Options: DENY\r\nContent-Security-Policy: default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline' https://fonts.googleapis.com; connect-src 'self'; font-src 'self' https://fonts.gstatic.com; form-action 'self'; base-uri 'none'; frame-ancestors 'none'\r\n{}\r\n",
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
        RequestError::PayloadTooLarge => {
            Response::text(413, "Payload Too Large", "payload too large\n")
        }
        RequestError::Forbidden => Response::text(403, "Forbidden", "forbidden\n"),
    }
}

#[cfg(test)]
mod tests {
    use super::{
        host_is_allowed, parse_request, request_error_response, RequestError, MAX_BODY_BYTES,
    };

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

    #[test]
    fn parse_request_accepts_known_routes_and_post_explain() {
        let request = parse_request(b"GET /resumen?from=bas%65&to=HEAD HTTP/1.1\r\n\r\n").unwrap();
        assert_eq!(request.path, "/resumen");
        assert_eq!(
            request.query,
            vec![
                ("from".to_string(), "base".to_string()),
                ("to".to_string(), "HEAD".to_string())
            ]
        );

        let form = b"token=a&consent=yes";
        let head = format!(
            "POST /explicar HTTP/1.1\r\nContent-Type: application/x-www-form-urlencoded\r\nContent-Length: {}\r\n\r\n",
            form.len()
        );
        let mut payload = head.into_bytes();
        payload.extend_from_slice(form);
        let request = parse_request(&payload).unwrap();
        assert_eq!(request.path, "/explicar");
        assert_eq!(request.form.len(), 2);
    }

    #[test]
    fn parse_request_rejects_oversized_body_and_bad_form_encoding() {
        let body = "a".repeat(MAX_BODY_BYTES + 1);
        let payload = format!(
            "POST /explicar HTTP/1.1\r\nContent-Type: application/x-www-form-urlencoded\r\nContent-Length: {}\r\n\r\n{}",
            body.len(),
            body
        );
        assert_eq!(
            parse_request(payload.as_bytes()),
            Err(RequestError::PayloadTooLarge)
        );

        let payload = "POST /explicar HTTP/1.1\r\nContent-Type: application/x-www-form-urlencoded\r\nContent-Length: 9\r\n\r\ntoken=%zz";
        assert_eq!(
            parse_request(payload.as_bytes()),
            Err(RequestError::Malformed)
        );
    }
}
