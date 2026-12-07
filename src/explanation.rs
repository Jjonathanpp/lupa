use crate::llm::{
    generate, LlmError, ENDPOINT, MISSING_API_KEY, MODEL, PROMPT_VERSION, REMOTE_ENDPOINT_REJECTED,
    SERVER_MISSING,
};
use sha2::{Digest, Sha256};
use std::fmt;
use std::io;
use std::path::Path;

/// Mensaje fijo: no repite el dossier, rutas ni datos del repo (D-32).
pub const CONSENT_REQUIRED: &str = "consentimiento requerido\n";

/// Mensaje fijo: una caché ilegible no se disfraza de respuesta del modelo.
pub const CACHE_UNAVAILABLE: &str = "caché no disponible\n";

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
    MissingApiKey,
    ServerMissing,
    CacheUnavailable,
}

impl fmt::Display for ExplanationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ConsentRequired => formatter.write_str(CONSENT_REQUIRED),
            Self::RemoteEndpoint => formatter.write_str(REMOTE_ENDPOINT_REJECTED),
            Self::MissingApiKey => formatter.write_str(MISSING_API_KEY),
            Self::ServerMissing => formatter.write_str(SERVER_MISSING),
            Self::CacheUnavailable => formatter.write_str(CACHE_UNAVAILABLE),
        }
    }
}

impl std::error::Error for ExplanationError {}

fn map_llm(error: LlmError) -> ExplanationError {
    match error {
        LlmError::RemoteEndpoint => ExplanationError::RemoteEndpoint,
        LlmError::MissingApiKey => ExplanationError::MissingApiKey,
        LlmError::ServerMissing => ExplanationError::ServerMissing,
    }
}

/// Puerta compartida: comprueba el permiso antes de leer la caché, validar el
/// endpoint, construir el prompt o llamar al transporte.
fn ensure_consent(consent: &Option<Consent>, dossier: &str) -> Result<(), ExplanationError> {
    let consent = consent.as_ref().ok_or(ExplanationError::ConsentRequired)?;
    if consent.dossier_hash != hash_dossier(dossier) {
        return Err(ExplanationError::ConsentRequired);
    }
    Ok(())
}

/// Pide una explicación al endpoint fijo con consentimiento (D-32).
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
    ensure_consent(&consent, dossier)?;
    generate(endpoint, dossier, transport).map_err(map_llm)
}

/// Ruta real: usa TCP local, pero pasa por la misma puerta de consentimiento.
/// La clave se exige dentro del transporte, después del permiso y antes de abrir
/// cualquier conexión; sin clave el error fijo es `MissingApiKey`.
/// No abre ninguna forma pública de enviar el dossier sin permiso.
pub fn explain_local(consent: Option<Consent>, dossier: &str) -> Result<String, ExplanationError> {
    ensure_consent(&consent, dossier)?;
    explain_at(ENDPOINT, consent, dossier, &crate::llm::tcp_transport)
}

/// Explicación con caché local. El permiso se exige antes de abrir la caché;
/// un acierto no envía el dossier. Un fallo de caché nunca se convierte en
/// una llamada al modelo: falla cerrado con un mensaje fijo.
pub fn explain_cached(
    data_dir: &Path,
    fingerprint: &str,
    consent: Option<Consent>,
    dossier: &str,
    transport: &dyn Fn(&str, &str) -> io::Result<String>,
) -> Result<String, ExplanationError> {
    ensure_consent(&consent, dossier)?;

    let cache_key = crate::explanation_cache::key(fingerprint, dossier, MODEL, PROMPT_VERSION);
    match crate::explanation_cache::load(data_dir, &cache_key) {
        Ok(Some(text)) => Ok(text),
        Ok(None) => {
            let text = explain_at(ENDPOINT, consent, dossier, transport)?;
            crate::explanation_cache::save(data_dir, &cache_key, &text)
                .map_err(|_| ExplanationError::CacheUnavailable)?;
            Ok(text)
        }
        Err(_) => Err(ExplanationError::CacheUnavailable),
    }
}
