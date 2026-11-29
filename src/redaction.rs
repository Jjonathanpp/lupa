use regex::Regex;
use std::sync::OnceLock;

// Patrones fijos de la política de privacidad (docs/config-example.md).
// La redacción se aplica al construir cada Claim y cada RiskFacts, antes de
// mostrar la ficha o guardarla en caché.
// Bearer va primero: sin esta pasada, el keyword vecino solo redacta la
// palabra "Bearer" y deja el secreto expuesto.
const PATTERNS: &[&str] = &[
    r"(?i)\bbearer\s+(\S+)",
    r#"(?i)(secret[_-]?access[_-]?key|client[_-]?secret|private[_-]?key|api[_-]?key|password|passwd|pwd|token|secret|access[_-]?key)(\s*[:=]\s*|\s+)("[^"]*"|'[^']*'|\S+)"#,
];

fn patterns() -> &'static [Regex] {
    static CACHE: OnceLock<Vec<Regex>> = OnceLock::new();
    CACHE.get_or_init(|| {
        PATTERNS
            .iter()
            .map(|pattern| Regex::new(pattern).expect("patrón de redacción fijo y válido"))
            .collect()
    })
}

pub fn redact(text: &str) -> String {
    patterns()
        .iter()
        .fold(text.to_string(), |current, pattern| {
            pattern.replace_all(&current, "$1$2[REDACTED]").into_owned()
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_api_key_password_and_token_values() {
        assert_eq!(
            redact("cargo run -- --api-key sk-test-123"),
            "cargo run -- --api-key [REDACTED]"
        );
        assert_eq!(redact("password=abc123"), "password=[REDACTED]");
        assert_eq!(redact("token: xyz"), "token: [REDACTED]");
    }
    #[test]
    fn redacts_compound_keys_bearer_and_quoted_values() {
        assert_eq!(redact("password: Bearer abc123"), "password: [REDACTED]");
        assert_eq!(
            redact("AWS_SECRET_ACCESS_KEY=abc123"),
            "AWS_SECRET_ACCESS_KEY=[REDACTED]"
        );
        assert_eq!(redact("password: \"hunter two\""), "password: [REDACTED]");
        assert_eq!(
            redact("client_secret='abcd 1234'"),
            "client_secret=[REDACTED]"
        );
    }

    #[test]
    fn redacts_isolated_bearer_value() {
        assert_eq!(
            redact("Authorization: Bearer sk-live-SECRETVALUE"),
            "Authorization: [REDACTED]"
        );
        assert_eq!(redact("Bearer abc123"), "[REDACTED]");
    }

    #[test]
    fn leaves_text_without_secrets_untouched() {
        assert_eq!(redact("cargo run"), "cargo run");
    }
}
