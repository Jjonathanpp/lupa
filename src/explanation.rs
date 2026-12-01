use crate::ollama::{generate, OllamaError, ENDPOINT, REMOTE_ENDPOINT_REJECTED};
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
            Self::RemoteEndpoint => formatter.write_str(REMOTE_ENDPOINT_REJECTED),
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

/// Única puerta pública de envío: comprueba el permiso antes de validar el
/// endpoint, construir el prompt o llamar al transporte. El permiso debe
/// corresponder al mismo dossier que se va a enviar.
pub fn explain_at(
    endpoint: &str,
    consent: Option<Consent>,
    dossier: &str,
    transport: &dyn Fn(&str, &str) -> io::Result<String>,
) -> Result<String, ExplanationError> {
    let consent = consent.ok_or(ExplanationError::ConsentRequired)?;
    if consent.dossier_hash != hash_dossier(dossier) {
        return Err(ExplanationError::ConsentRequired);
    }
    generate(endpoint, dossier, transport).map_err(map_ollama)
}
/// Ruta real: usa TCP local, pero pasa por la misma puerta de consentimiento.
/// No abre ninguna forma pública de enviar el dossier sin permiso.
pub fn explain_local(consent: Option<Consent>, dossier: &str) -> Result<String, ExplanationError> {
    explain_at(ENDPOINT, consent, dossier, &crate::ollama::tcp_transport)
}

/// Stub temporal sin caché: el contrato debe fallar.
pub fn explain_cached(
    _data_dir: &std::path::Path,
    _fingerprint: &str,
    consent: Option<Consent>,
    dossier: &str,
    transport: &dyn Fn(&str, &str) -> io::Result<String>,
) -> Result<String, ExplanationError> {
    explain(consent, dossier, transport)
}
