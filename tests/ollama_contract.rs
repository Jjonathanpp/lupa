use lupa::ollama::{generate, OllamaError, ENDPOINT, MODEL, SERVER_MISSING, TIMEOUT};
use std::cell::Cell;
use std::time::Duration;

#[test]
fn ollama_client_rejects_remote_endpoint_and_missing_server() {
    assert_eq!(TIMEOUT, Duration::from_secs(30));

    let calls = Cell::new(0);
    let fake = |endpoint: &str, body: &str| -> std::io::Result<String> {
        calls.set(calls.get() + 1);
        assert_eq!(endpoint, ENDPOINT);
        assert!(body.contains(MODEL), "el cuerpo debe pedir el modelo fijo");
        assert!(body.contains("RADAR-CANARY"), "el cuerpo debe llevar el dossier");
        Ok(r#"{"response":"explicación"}"#.into())
    };

    for remote in [
        "http://192.168.1.5:11434",
        "http://localhost:11434",
        "http://127.0.0.1:11435",
        "https://127.0.0.1:11434",
    ] {
        assert_eq!(
            generate(remote, "RADAR-CANARY", &fake),
            Err(OllamaError::RemoteEndpoint),
            "rechaza {remote} antes de conectar"
        );
    }
    assert_eq!(calls.get(), 0, "el rechazo abrió conexión");

    assert!(generate(ENDPOINT, "RADAR-CANARY", &fake).is_ok());
    assert_eq!(calls.get(), 1);

    let canary = format!("{} sk-test-canary", env!("CARGO_MANIFEST_DIR"));
    let fail = |_: &str, _: &str| Err(std::io::Error::other(canary));
    let dossier = "RADAR-CANARY".to_string();
    let error = generate(ENDPOINT, &dossier, &fail).unwrap_err();
    assert_eq!(error, OllamaError::ServerMissing);
    let text = error.to_string();
    assert_eq!(text, SERVER_MISSING);
    assert!(!text.contains(env!("CARGO_MANIFEST_DIR")));
    assert!(!text.contains("sk-test-canary"));
    assert!(!text.contains(&dossier));
    assert_eq!(dossier, "RADAR-CANARY", "el Radar se conserva");
}
