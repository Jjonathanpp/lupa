use lupa::explanation::{explain, explain_at, Consent, ExplanationError, CONSENT_REQUIRED};
use lupa::ollama::{ENDPOINT, SERVER_MISSING};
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

    let denied = explain_at(ENDPOINT, None, "RADAR-CANARY", &fake);
    assert_eq!(calls.get(), 0, "sin consentimiento no se envía");
    assert_eq!(denied, Err(ExplanationError::ConsentRequired));
}

#[test]
fn no_public_send_path_bypasses_consent() {
    let calls = Cell::new(0);
    let fake = fake_transport(&calls);

    let denied = explain_at("http://192.168.1.5:11434", None, "RADAR-CANARY", &fake);
    assert_eq!(calls.get(), 0, "ninguna ruta pública envía sin permiso");
    assert_eq!(denied, Err(ExplanationError::ConsentRequired));
}

#[test]
fn explicit_consent_allows_one_send() {
    let calls = Cell::new(0);
    let fake = fake_transport(&calls);
    let consent = Consent::for_dossier("RADAR-CANARY");

    let allowed = explain(Some(consent), "RADAR-CANARY", &fake);
    assert_eq!(allowed, Ok("explicación".to_string()));
    assert_eq!(calls.get(), 1, "con consentimiento se envía una vez");
}

#[test]
fn explain_rejects_missing_consent_before_sending() {
    let calls = Cell::new(0);
    let fake = fake_transport(&calls);

    let denied = explain(None, "RADAR-CANARY", &fake);

    assert_eq!(calls.get(), 0, "sin consentimiento no se envía");
    assert_eq!(denied, Err(ExplanationError::ConsentRequired));
}

#[test]
fn consent_is_bound_to_the_dossier() {
    let calls = Cell::new(0);
    let fake = fake_transport(&calls);
    let consent = Consent::for_dossier("otro dossier");

    let denied = explain_at(ENDPOINT, Some(consent), "RADAR-CANARY", &fake);
    assert_eq!(calls.get(), 0, "el permiso no sirve para otro dossier");
    assert_eq!(denied, Err(ExplanationError::ConsentRequired));
}

#[test]
fn consent_error_is_fixed() {
    let calls = Cell::new(0);
    let fake = fake_transport(&calls);

    let error = explain_at(ENDPOINT, None, "RADAR-CANARY", &fake).unwrap_err();
    assert_eq!(error, ExplanationError::ConsentRequired);
    assert_eq!(error.to_string(), CONSENT_REQUIRED);
    assert!(!error.to_string().contains("RADAR-CANARY"));
    assert_eq!(calls.get(), 0);
}

#[test]
fn server_missing_error_is_fixed() {
    let calls = Cell::new(0);
    let fail = |_: &str, _: &str| {
        calls.set(calls.get() + 1);
        Err(std::io::Error::other("sk-transport-canary"))
    };
    let consent = Consent::for_dossier("RADAR-CANARY");

    let error = explain_at(ENDPOINT, Some(consent), "RADAR-CANARY", &fail).unwrap_err();
    assert_eq!(error, ExplanationError::ServerMissing);
    assert_eq!(error.to_string(), SERVER_MISSING);
    assert!(!error.to_string().contains("sk-transport-canary"));
    assert_eq!(calls.get(), 1);
}

#[test]
fn local_path_requires_consent_before_connecting() {
    let error = lupa::explanation::explain_local(None, "RADAR-CANARY").unwrap_err();
    assert_eq!(error, ExplanationError::ConsentRequired);
    assert_eq!(error.to_string(), CONSENT_REQUIRED);
}

#[test]
fn explain_local_rejects_consent_bound_to_other_dossier() {
    let consent = Consent::for_dossier("otro dossier");

    let denied = lupa::explanation::explain_local(Some(consent), "RADAR-CANARY");

    assert_eq!(denied, Err(ExplanationError::ConsentRequired));
    assert_eq!(denied.unwrap_err().to_string(), CONSENT_REQUIRED);
}
