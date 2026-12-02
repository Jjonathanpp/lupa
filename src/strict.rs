use crate::domain::{Claim, EvidenceRef};
use crate::evidence::{is_valid_claim, render};
use crate::redaction::redact;
use std::collections::HashSet;
use std::path::Path;

/// Texto fijo cuando no hay evidencia verificable (D-34).
pub const UNKNOWN: &str = "no lo sé";

/// Valida afirmaciones en modo estricto: conserva las citas verificables y
/// convierte el resto en «no lo sé». No muta la entrada, no usa red y no
/// escribe archivos.
pub fn validate(repo: &Path, claims: &[Claim]) -> Vec<Claim> {
    claims
        .iter()
        .map(|claim| validate_one(repo, claim))
        .collect()
}

fn validate_one(repo: &Path, claim: &Claim) -> Claim {
    if !is_valid_claim(repo, claim) || !supported_by_cited_lines(repo, claim) {
        return Claim {
            text: UNKNOWN.to_string(),
            evidence: Vec::new(),
        };
    }
    Claim {
        text: redact(&claim.text),
        evidence: claim.evidence.clone(),
    }
}

/// Adaptador para texto libre: convierte cada línea con cita en una Claim y
/// aplica el mismo validador estricto. Nunca interpreta el texto como orden.
pub fn validate_text(repo: &Path, text: &str) -> String {
    let claims: Vec<Claim> = text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let (body, evidence) = parse_line(line);
            Claim {
                text: body.to_string(),
                evidence,
            }
        })
        .collect();

    validate(repo, &claims)
        .into_iter()
        .map(|claim| match claim.evidence.first() {
            Some(reference) => format!("{} [{}]", claim.text, render(reference)),
            None => claim.text,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Toma la última cita al final de la línea, con o sin número de línea. El
/// resto se considera texto de la afirmación. Una cita inválida se deja como
/// evidencia y validate la convierte en «no lo sé».
fn parse_line(line: &str) -> (&str, Vec<EvidenceRef>) {
    let trimmed = line.trim();
    let (Some(open), true) = (trimmed.rfind('['), trimmed.ends_with(']')) else {
        return (trimmed, Vec::new());
    };
    let inner = &trimmed[open + 1..trimmed.len() - 1];
    if inner.is_empty() || inner.contains('[') || inner.contains(']') {
        return (trimmed, Vec::new());
    }

    let (path, number) = match inner.rfind(':') {
        Some(index) => match inner[index + 1..].parse::<u32>() {
            Ok(number) => (&inner[..index], Some(number)),
            Err(_) => (inner, None),
        },
        None => (inner, None),
    };

    (
        trimmed[..open].trim(),
        vec![EvidenceRef {
            path: path.to_string(),
            line: number,
        }],
    )
}

/// Una cita válida no basta: el texto debe compartir al menos una palabra
/// significativa con la línea citada (D-17 permite directorios sin línea,
/// donde se compara con el nombre del directorio). Así una afirmación
/// inventada con una cita ajena pasa a «no lo sé».
fn supported_by_cited_lines(repo: &Path, claim: &Claim) -> bool {
    claim.evidence.iter().all(|reference| match reference.line {
        None => supported_by_folder(repo, claim, reference),
        Some(line) => supported_by_line(repo, claim, reference, line),
    })
}

fn supported_by_folder(repo: &Path, claim: &Claim, reference: &crate::domain::EvidenceRef) -> bool {
    let path = Path::new(&reference.path);
    let Some(name) = path.file_name() else {
        return false;
    };
    if !repo.join(path).is_dir() {
        return false;
    }
    shares_word(&claim.text, &name.to_string_lossy())
}

fn supported_by_line(
    repo: &Path,
    claim: &Claim,
    reference: &crate::domain::EvidenceRef,
    line: u32,
) -> bool {
    if line == 0 {
        return false;
    }
    let Ok(text) = std::fs::read_to_string(repo.join(&reference.path)) else {
        return false;
    };
    let Some(cited) = text.lines().nth((line - 1) as usize) else {
        return false;
    };
    shares_word(&claim.text, cited)
}

fn shares_word(claim: &str, cited: &str) -> bool {
    let claim_words = words(claim);
    words(cited).iter().any(|word| claim_words.contains(word))
}

fn words(text: &str) -> HashSet<String> {
    text.to_lowercase()
        .split(|character: char| !character.is_alphanumeric())
        .filter(|word| word.chars().count() >= 4)
        .map(|word| word.to_string())
        .collect()
}
