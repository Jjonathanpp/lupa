mod support;

use lupa::explanation::{explain_cached, Consent, ExplanationError, CONSENT_REQUIRED};
use lupa::explanation_cache::{key, load, save};
use lupa::llm::{ENDPOINT, MODEL, PROMPT_VERSION};
use std::cell::Cell;
use std::io;
use std::path::{Path, PathBuf};
use support::TempRepo;

#[test]
fn explanation_cache_key_includes_dossier_model_and_prompt() {
    let fingerprint = "a".repeat(64);
    let dossier = "lenguaje: Rust [Cargo.toml:1]";
    let base = key(&fingerprint, dossier, MODEL, PROMPT_VERSION);

    assert_ne!(
        base,
        key(&fingerprint, dossier, "otro-modelo", PROMPT_VERSION),
        "otro modelo debe dar otra clave"
    );
    assert_ne!(
        base,
        key(&fingerprint, dossier, MODEL, "otra-version"),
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

#[test]
fn explanation_cache_round_trip_is_keyed_by_input() {
    let data = TempRepo::new();
    let left = key(&"a".repeat(64), "dossier", MODEL, PROMPT_VERSION);
    let right = key(&"a".repeat(64), "otro dossier", MODEL, PROMPT_VERSION);

    save(&data.path, &left, "explicación").unwrap();

    assert_eq!(load(&data.path, &left).unwrap(), Some("explicación".into()));
    assert_eq!(load(&data.path, &right).unwrap(), None);
    save(&data.path, &right, "otra explicación").unwrap();
    assert_eq!(
        load(&data.path, &left).unwrap(),
        Some("explicación".into()),
        "otra clave no debe sobrescribir la primera"
    );
}

#[test]
fn explanation_cache_rejects_unsafe_keys() {
    let data = TempRepo::new();

    for bad in ["../../escape", "C:/escape", "abc"] {
        assert!(save(&data.path, bad, "explicación").is_err(), "clave {bad}");
        assert!(load(&data.path, bad).is_err(), "clave {bad}");
    }
    assert!(!data.path.parent().unwrap().join("escape.txt").exists());
}

#[test]
fn explanation_cache_rejects_oversized_and_non_utf8_payloads() {
    let data = TempRepo::new();
    let value = key(&"a".repeat(64), "dossier", MODEL, PROMPT_VERSION);
    let too_big = "x".repeat(1_000_001);

    assert!(save(&data.path, &value, &too_big).is_err());

    let path = data
        .path
        .join("cache")
        .join("explanation")
        .join(format!("{value}.txt"));
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, [0xffu8]).unwrap();
    let error = load(&data.path, &value).unwrap_err();
    assert_eq!(error.to_string(), "caché corrupta: explicación inválida");
    assert!(!error.to_string().contains("explanation"));
}

#[test]
fn explain_cached_requires_consent_before_reading_cache() {
    let data = TempRepo::new();
    let fingerprint = "a".repeat(64);
    let dossier = "RADAR-CANARY";
    let value = key(&fingerprint, dossier, MODEL, PROMPT_VERSION);
    save(&data.path, &value, "explicación cacheada").unwrap();
    let calls = Cell::new(0);
    let fake = |_: &str, _: &str| {
        calls.set(calls.get() + 1);
        Err(io::Error::other("no debe llamarse"))
    };

    let denied = explain_cached(&data.path, &fingerprint, None, dossier, &fake);

    assert_eq!(denied, Err(ExplanationError::ConsentRequired));
    assert_eq!(denied.unwrap_err().to_string(), CONSENT_REQUIRED);
    assert_eq!(calls.get(), 0, "sin permiso no se abre la caché");
}

#[test]
fn explain_cached_returns_cached_text_without_sending_dossier() {
    let data = TempRepo::new();
    let fingerprint = "a".repeat(64);
    let dossier = "RADAR-CANARY";
    let value = key(&fingerprint, dossier, MODEL, PROMPT_VERSION);
    save(&data.path, &value, "explicación cacheada").unwrap();
    let consent = Consent::for_dossier(dossier);
    let calls = Cell::new(0);
    let fake = |_: &str, _: &str| {
        calls.set(calls.get() + 1);
        Err(io::Error::other("no debe llamarse"))
    };

    let result = explain_cached(&data.path, &fingerprint, Some(consent), dossier, &fake);

    assert_eq!(result, Ok("explicación cacheada".to_string()));
    assert_eq!(calls.get(), 0, "un acierto de caché no envía el dossier");
}

#[test]
fn explain_cached_saves_first_response_and_reuses_it() {
    let data = TempRepo::new();
    let fingerprint = "a".repeat(64);
    let dossier = "RADAR-CANARY";
    let value = key(&fingerprint, dossier, MODEL, PROMPT_VERSION);
    let calls = Cell::new(0);
    let ok = |endpoint: &str, body: &str| {
        calls.set(calls.get() + 1);
        assert_eq!(endpoint, ENDPOINT);
        assert!(body.contains("RADAR-CANARY"));
        Ok(r#"{"choices":[{"message":{"role":"assistant","content":"primera"}}]}"#.to_string())
    };

    let first = explain_cached(
        &data.path,
        &fingerprint,
        Some(Consent::for_dossier(dossier)),
        dossier,
        &ok,
    )
    .unwrap();
    assert_eq!(first, "primera");
    assert_eq!(calls.get(), 1);
    assert_eq!(load(&data.path, &value).unwrap(), Some("primera".into()));

    let forbidden = |_: &str, _: &str| {
        calls.set(calls.get() + 1);
        Err(io::Error::other("no debe llamarse"))
    };
    let second = explain_cached(
        &data.path,
        &fingerprint,
        Some(Consent::for_dossier(dossier)),
        dossier,
        &forbidden,
    )
    .unwrap();
    assert_eq!(second, "primera");
    assert_eq!(calls.get(), 1, "el segundo uso debe venir de la caché");

    let changed = explain_cached(
        &data.path,
        &"b".repeat(64),
        Some(Consent::for_dossier(dossier)),
        dossier,
        &ok,
    )
    .unwrap();
    assert_eq!(changed, "primera");
    assert_eq!(
        calls.get(),
        2,
        "otra huella del repo debe pedir otra explicación"
    );
}

#[cfg(windows)]
struct JunctionGuard(PathBuf);

#[cfg(windows)]
impl Drop for JunctionGuard {
    fn drop(&mut self) {
        // Borra solo el punto de unión; nunca su destino.
        let _ = std::fs::remove_dir(&self.0);
    }
}

#[cfg(windows)]
fn create_junction(link: &Path, target: &Path) -> JunctionGuard {
    let output = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(link.as_os_str())
        .arg(target.as_os_str())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "mklink /J: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    JunctionGuard(link.to_path_buf())
}

#[cfg(windows)]
#[test]
fn explanation_cache_load_rejects_junction_parent() {
    let outside = TempRepo::new();
    let data = TempRepo::new();
    let value = key(&"a".repeat(64), "dossier", MODEL, PROMPT_VERSION);
    let _junction = create_junction(&data.path.join("cache"), &outside.path);
    let planted = outside
        .path
        .join("explanation")
        .join(format!("{value}.txt"));
    std::fs::create_dir_all(planted.parent().unwrap()).unwrap();
    std::fs::write(&planted, "explicación ajena").unwrap();

    let error = load(&data.path, &value).unwrap_err();

    assert_eq!(error.to_string(), "caché corrupta: explicación inválida");
    assert!(!error.to_string().contains("outside"));
}

#[cfg(windows)]
#[test]
fn explanation_cache_save_rejects_junction_parent() {
    let outside = TempRepo::new();
    let data = TempRepo::new();
    let value = key(&"a".repeat(64), "dossier", MODEL, PROMPT_VERSION);
    let _junction = create_junction(&data.path.join("cache"), &outside.path);

    let error = save(&data.path, &value, "explicación").unwrap_err();

    assert_eq!(error.to_string(), "caché corrupta: explicación inválida");
    assert!(!outside
        .path
        .join("explanation")
        .join(format!("{value}.txt"))
        .exists());
}

#[cfg(windows)]
#[test]
fn explanation_cache_rejects_junction_at_second_level() {
    let outside = TempRepo::new();
    let data = TempRepo::new();
    let value = key(&"a".repeat(64), "dossier", MODEL, PROMPT_VERSION);
    std::fs::create_dir_all(data.path.join("cache")).unwrap();
    let _junction = create_junction(&data.path.join("cache").join("explanation"), &outside.path);
    let planted = outside.path.join(format!("{value}.txt"));
    std::fs::write(&planted, "explicación ajena").unwrap();

    let load_error = load(&data.path, &value).unwrap_err();
    let save_error = save(&data.path, &value, "otra explicación").unwrap_err();

    assert_eq!(
        load_error.to_string(),
        "caché corrupta: explicación inválida"
    );
    assert_eq!(
        save_error.to_string(),
        "caché corrupta: explicación inválida"
    );
    assert_eq!(
        std::fs::read_to_string(&planted).unwrap(),
        "explicación ajena",
        "save no debe sobrescribir el destino del junction"
    );
}
