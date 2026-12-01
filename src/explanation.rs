use crate::ollama::{generate, ENDPOINT};
use std::fmt;
use std::io;

/// Mensaje fijo: no repite el dossier, rutas ni datos del repo (D-32).
pub const CONSENT_REQUIRED: &str = "consentimiento requerido\n";

/// Permiso explícito. Solo Some(Consent) autoriza enviar el dossier.
pub struct Consent;

#[derive(Debug, PartialEq, Eq)]
pub enum ExplanationError {
    ConsentRequired,
    ServerMissing,
}

impl fmt::Display for ExplanationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ConsentRequired => formatter.write_str(CONSENT_REQUIRED),
            Self::ServerMissing => formatter.write_str(crate::ollama::SERVER_MISSING),
        }
    }
}

impl std::error::Error for ExplanationError {}

/// Pide una explicación solo si hay consentimiento explícito (D-32).
/// Sin permiso no se construye ni se envía nada al modelo local.
pub fn explain(
    consent: Option<Consent>,
    dossier: &str,
    transport: &dyn Fn(&str, &str) -> io::Result<String>,
) -> Result<String, ExplanationError> {
    consent.ok_or(ExplanationError::ConsentRequired)?;
    generate(ENDPOINT, dossier, transport).map_err(|_| ExplanationError::ServerMissing)
}
