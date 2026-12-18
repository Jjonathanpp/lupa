use crate::errors::LupaError;

/// Los detalles del error nunca salen del proceso: solo estado y texto fijo.
pub fn status_for(error: &LupaError) -> u16 {
    match error {
        LupaError::InvalidRepo(_) => 400,
        _ => 500,
    }
}

pub fn fixed_error_body(error: &LupaError) -> &'static str {
    match error {
        LupaError::InvalidRepo(_) => "repo no disponible\n",
        LupaError::GitUnavailable(_) | LupaError::GitFailed(_) => "git no disponible\n",
        LupaError::InvalidConfig(_) => "configuración inválida\n",
        LupaError::CorruptCache(_) => "caché no disponible\n",
        _ => "error interno\n",
    }
}

pub fn reason_for(status: u16) -> &'static str {
    match status {
        200 => "OK",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        409 => "Conflict",
        413 => "Payload Too Large",
        415 => "Unsupported Media Type",
        431 => "Request Header Fields Too Large",
        503 => "Service Unavailable",
        500 => "Internal Server Error",
        _ => "Internal Server Error",
    }
}

#[cfg(test)]
mod tests {
    use super::{fixed_error_body, reason_for, status_for};
    use crate::errors::LupaError;

    #[test]
    fn every_variant_has_a_fixed_message() {
        let errors = [
            LupaError::InvalidRepo("x".to_string()),
            LupaError::GitUnavailable("x".to_string()),
            LupaError::GitFailed("x".to_string()),
            LupaError::InvalidConfig("x".to_string()),
            LupaError::CorruptCache("x".to_string()),
            LupaError::Io(std::io::Error::other("x")),
        ];
        for error in errors {
            let body = fixed_error_body(&error);
            assert!(body.ends_with('\n'));
            assert!(!body.contains('x'));
            assert!(!reason_for(status_for(&error)).is_empty());
        }
    }
}
