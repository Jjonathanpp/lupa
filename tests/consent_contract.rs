use lupa::explanation::{explain, Consent, ExplanationError, CONSENT_REQUIRED};
use lupa::ollama::ENDPOINT;
use std::cell::Cell;

fn fake_transport(calls: &Cell<usize>) -> impl Fn(&str, &str) -> std::io::Result<String> + '_ {
    move |endpoint, body| {
        calls.set(calls.get() + 1);
        assert_eq!(endpoint, ENDPOINT);
        assert!(body.contains("RADAR-CANARY"), "debe llevar el dossier");
        Ok(r#"{"response":"explicación"}"#.into())
    }
}

#[test]
fn consent_required_before_dossier_is_sent() {
    let calls = Cell::new(0);
    let fake = fake_transport(&calls);

    let denied = explain(None, "RADAR-CANARY", &fake);
    assert_eq!(calls.get(), 0, "sin consentimiento no se envía");
    assert_eq!(denied, Err(ExplanationError::ConsentRequired));

    let allowed = explain(Some(Consent), "RADAR-CANARY", &fake);
    assert_eq!(allowed, Ok("explicación".to_string()));
    assert_eq!(calls.get(), 1, "con consentimiento se envía una vez");
}

#[test]
fn consent_error_is_fixed() {
    let calls = Cell::new(0);
    let fake = fake_transport(&calls);

    let error = explain(None, "sk-dossier-canary", &fake).unwrap_err();
    assert_eq!(error, ExplanationError::ConsentRequired);
    assert_eq!(error.to_string(), CONSENT_REQUIRED);
    assert!(!error.to_string().contains("sk-dossier-canary"));
    assert_eq!(calls.get(), 0);
}
