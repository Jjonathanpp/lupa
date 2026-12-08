use crate::checks::{check_diff, CheckFinding};
use crate::domain::UnifiedDiff;
use crate::errors::Result;
use crate::explanation::{explain_at, Consent};
use crate::llm::ENDPOINT;
use crate::strict;
use std::io;
use std::path::Path;

/// Mensaje fijo cuando el modelo no responde: el review determinista sigue.
pub const AI_UNAVAILABLE: &str = "revisión IA no disponible; solo hallazgos deterministas";
/// Mensaje fijo cuando no hubo consentimiento: no se envio nada al modelo.
pub const AI_SKIPPED: &str = "revisión IA omitida; solo hallazgos deterministas";
/// Mismo tope que el dossier del hito 2 (S-007).
pub const MAX_DOSSIER_CHARS: usize = 12_000;

/// Resultado de la parte con IA. La ausencia de modelo no es un error: el
/// review determinista ya tiene valor por si solo.
#[derive(Debug, PartialEq, Eq)]
pub enum AiReview {
    /// Texto del modelo pasado por el validador estricto (citas verificadas).
    Validated(String),
    /// El modelo no respondio; se conservan los hallazgos deterministas.
    Unavailable,
    /// No se pidio consentimiento; no se envio nada.
    Skipped,
}

#[derive(Debug, PartialEq, Eq)]
pub struct DiffReview {
    pub findings: Vec<CheckFinding>,
    pub ai: AiReview,
}

/// Construye el dossier del diff ya redactado y acotado por caracteres.
/// Cada linea lleva `archivo:línea`, que es lo que el modelo debe citar.
/// No agrega instrucciones: el validador estricto descarta lo no verificable.
pub fn build_dossier(diff: &UnifiedDiff, max_chars: usize) -> String {
    let mut out = String::new();
    let mut used = 0usize;
    for line in diff.render().lines() {
        let cost = line.chars().count() + 1;
        if used + cost > max_chars {
            break;
        }
        used += cost;
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// Revisa un diff combinando chequeos deterministas con una opinion del modelo.
///
/// - Los hallazgos deterministas siempre se calculan, incluso sin IA.
/// - Si hay consentimiento, el dossier se envia al endpoint fijo y la respuesta
///   se valida en modo estricto: sin cita verificable se convierte en «no lo sé».
/// - Si falta el modelo o el consentimiento, degrada sin fallar.
pub fn review_diff(
    repo: &Path,
    diff: &UnifiedDiff,
    dossier: &str,
    consent: Option<Consent>,
    transport: &dyn Fn(&str, &str) -> io::Result<String>,
) -> Result<DiffReview> {
    let findings = check_diff(repo, diff)?;
    let ai = match consent {
        None => AiReview::Skipped,
        Some(consent) => match explain_at(ENDPOINT, Some(consent), dossier, transport) {
            Ok(raw) => AiReview::Validated(strict::validate_text(repo, &raw)),
            Err(_) => AiReview::Unavailable,
        },
    };
    Ok(DiffReview { findings, ai })
}
