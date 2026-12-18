use regex::Regex;
use std::sync::OnceLock;

// Patrones fijos de la politica de privacidad (docs/config-example.md).
// La redaccion se aplica al construir cada Claim y cada RiskFacts, antes de
// mostrar la ficha o guardarla en cache.
// Cada patron lleva su reemplazo: Bearer no tiene grupos de keyword, asi que
// reutilizar la plantilla compartida volveria a emitir el secreto.
const PATTERNS: &[(&str, &str)] = &[
    (r#"(?i)\bbearer\s+("[^"]*"|'[^']*'|\S+)"#, "[REDACTED]"),
    (
        r#"(?i)(secret[_-]?access[_-]?key|client[_-]?secret|private[_-]?key|api[_-]?key|password|passwd|pwd|token|secret|access[_-]?key)(\s*[:=]\s*)("[^"]*"|'[^']*'|\S+)"#,
        "$1$2[REDACTED]",
    ),
    (
        r#"(?i)(--?[a-z0-9_-]*(?:key|token|password|secret|passwd|pwd)[a-z0-9_-]*)(\s*[:=]\s*|\s+)("[^"]*"|'[^']*'|\S+)"#,
        "$1$2[REDACTED]",
    ),
];

fn entries() -> &'static [(Regex, &'static str)] {
    static CACHE: OnceLock<Vec<(Regex, &'static str)>> = OnceLock::new();
    CACHE.get_or_init(|| {
        PATTERNS
            .iter()
            .map(|(pattern, replacement)| {
                (
                    Regex::new(pattern).expect("patron de redaccion fijo y valido"),
                    *replacement,
                )
            })
            .collect()
    })
}

pub fn redact(text: &str) -> String {
    entries()
        .iter()
        .fold(text.to_string(), |current, (pattern, replacement)| {
            pattern.replace_all(&current, *replacement).into_owned()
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
    fn redacts_quoted_bearer_value_without_leaking_fragment() {
        assert_eq!(redact("Bearer \"abc def\""), "[REDACTED]");
        assert_eq!(
            redact("authorization: Bearer 'abc def'"),
            "authorization: [REDACTED]"
        );
    }

    #[test]
    fn leaves_normal_language_mentions_of_keywords_untouched() {
        assert_eq!(redact("fix token refresh race"), "fix token refresh race");
        assert_eq!(
            redact("fix: password policy updated"),
            "fix: password policy updated"
        );
        assert_eq!(redact("secret sharing scheme"), "secret sharing scheme");
    }

    #[test]
    fn leaves_text_without_secrets_untouched() {
        assert_eq!(redact("cargo run"), "cargo run");
    }
}
