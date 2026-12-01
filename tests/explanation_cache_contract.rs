use lupa::explanation_cache::key;
use lupa::ollama::{MODEL, PROMPT_VERSION};

#[test]
fn explanation_cache_key_includes_dossier_model_and_prompt() {
    let fingerprint = "a".repeat(64);
    let dossier = "lenguaje: Rust [Cargo.toml:1]";
    let base = key(&fingerprint, dossier, MODEL, PROMPT_VERSION);

    assert_ne!(
        base,
        key(&fingerprint, dossier, "llama3.1", PROMPT_VERSION),
        "otro modelo debe dar otra clave"
    );
    assert_ne!(
        base,
        key(&fingerprint, dossier, MODEL, "v2"),
        "otra versión del prompt debe dar otra clave"
    );
}

#[test]
fn explanation_cache_key_tracks_repo_and_dossier() {
    let fingerprint = "a".repeat(64);
    let dossier = "lenguaje: Rust [Cargo.toml:1]";
    let base = key(&fingerprint, dossier, MODEL, PROMPT_VERSION);

    assert_ne!(
        base,
        key(&"b".repeat(64), dossier, MODEL, PROMPT_VERSION),
        "otra huella del repo debe dar otra clave"
    );
    assert_ne!(
        base,
        key(
            &fingerprint,
            "lenguaje: Go [go.mod:1]",
            MODEL,
            PROMPT_VERSION
        ),
        "otro dossier debe dar otra clave"
    );
}

#[test]
fn explanation_cache_key_is_fixed_safe_hex() {
    let value = key(&"a".repeat(64), "RADAR-CANARY", MODEL, PROMPT_VERSION);
    assert_eq!(value.len(), 64, "la clave debe tener 64 caracteres");
    assert!(
        value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)),
        "la clave debe ser hex minúsculo sin rutas ni separadores"
    );
    assert!(
        !value.contains("RADAR-CANARY"),
        "la clave no ecoa el dossier"
    );
}

#[test]
fn explanation_cache_key_separates_field_boundaries() {
    let left = key("a", "bc", MODEL, PROMPT_VERSION);
    let right = key("ab", "c", MODEL, PROMPT_VERSION);
    assert_ne!(left, right, "los campos no deben poder confundirse");
}
