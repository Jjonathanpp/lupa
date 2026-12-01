use crate::ollama::{generate, OllamaError, ENDPOINT};
use sha2::{Digest, Sha256};
use std::fmt;
use std::io;

/// Mensaje fijo: no repite el dossier, rutas ni datos del repo (D-32).
pub const CONSENT_REQUIRED: &str = "consentimiento requerido\n";

/// Permiso explícito y ligado al contenido revisado. El campo es privado:
/// no se puede fabricar un permiso para un dossier distinto.
pub struct Consent {
    dossier_hash: String,
}

impl Consent {
    /// Se crea después de que el usuario apruebe el preview del dossier.
    pub fn for_dossier(dossier: &str) -> Self {
        Self {
            dossier_hash: hash_dossier(dossier),
        }
    }
}

fn hash_dossier(dossier: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(dossier.as_bytes());
    crate::evidence::hex(&hasher.finalize())
}

#[derive(Debug, PartialEq, Eq)]
pub enum ExplanationError {
    ConsentRequired,
    RemoteEndpoint,
    ServerMissing,
}

impl fmt::Display for ExplanationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ConsentRequired => formatter.write_str(CONSENT_REQUIRED),
            Self::RemoteEndpoint => formatter.write_str("endpoint remoto rechazado"),
            Self::ServerMissing => formatter.write_str(crate::ollama::SERVER_MISSING),
        }
    }
}

impl std::error::Error for ExplanationError {}

fn map_ollama(error: OllamaError) -> ExplanationError {
    match error {
        OllamaError::RemoteEndpoint => ExplanationError::RemoteEndpoint,
        OllamaError::ServerMissing => ExplanationError::ServerMissing,
    }
}

/// Pide una explicación al endpoint fijo (D-30) con consentimiento (D-32).
pub fn explain(
    consent: Option<Consent>,
    dossier: &str,
    transport: &dyn Fn(&str, &str) -> io::Result<String>,
) -> Result<String, ExplanationError> {
    explain_at(ENDPOINT, consent, dossier, transport)
}

/// Stub temporal: aún no comprueba el permiso, delo el RED por assertion.
pub fn explain_at(
    endpoint: &str,
    _consent: Option<Consent>,
    dossier: &str,
    transport: &dyn Fn(&str, &str) -> io::Result<String>,
) -> Result<String, ExplanationError> {
    generate(endpoint, dossier, transport).map_err(map_ollama)
}
