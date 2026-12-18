use crate::domain::{Claim, EvidenceRef};
use crate::evidence::{is_valid_claim, render};
use crate::redaction::redact;
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// Texto fijo cuando no hay evidencia verificable (D-34).
pub const UNKNOWN: &str = "no lo sé";

/// Valida afirmaciones en modo estricto: conserva las citas verificables y
/// convierte el resto en «no lo sé». No muta la entrada, no usa red y no
/// escribe archivos.
pub fn validate(repo: &Path, claims: &[Claim]) -> Vec<Claim> {
    claims
        .iter()
        .map(|claim| validate_one(repo, claim, &HashMap::new()))
        .collect()
}

fn validate_one(repo: &Path, claim: &Claim, facts: &HashMap<String, Vec<String>>) -> Claim {
    let supported = supported_by_cited_lines(repo, claim) || backed_by_dossier(claim, facts);
    if !is_valid_claim(repo, claim) || !supported {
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
    validate_text_against(repo, text, &HashMap::new())
}

/// Igual que `validate_text`, pero además acepta una afirmación si comparte
/// una palabra significativa con el hecho que el propio lupa extrajo para esa
/// misma cita en el dossier. El dossier es determinista y no viene del modelo;
/// solo cuenta el texto del hecho, nunca su etiqueta, y solo para su cita.
pub fn validate_text_with_dossier(repo: &Path, text: &str, dossier: &str) -> String {
    validate_text_against(repo, text, &dossier_facts(dossier))
}

/// Cita renderizada (`ruta:línea`) → textos de los hechos que la usan.
fn dossier_facts(dossier: &str) -> HashMap<String, Vec<String>> {
    let mut facts: HashMap<String, Vec<String>> = HashMap::new();
    for line in dossier.lines() {
        let Some((_, rest)) = line.split_once(": ") else {
            continue;
        };
        let rest = rest.trim_end();
        let (Some(open), true) = (rest.rfind('['), rest.ends_with(']')) else {
            continue;
        };
        let fact = rest[..open].trim();
        for cite in rest[open + 1..rest.len() - 1].split(", ") {
            facts
                .entry(cite.trim().to_string())
                .or_default()
                .push(fact.to_string());
        }
    }
    facts
}

fn backed_by_dossier(claim: &Claim, facts: &HashMap<String, Vec<String>>) -> bool {
    let [reference] = claim.evidence.as_slice() else {
        return false;
    };
    facts
        .get(&render(reference))
        .is_some_and(|texts| texts.iter().any(|fact| shares_word(&claim.text, fact)))
}

fn validate_text_against(repo: &Path, text: &str, facts: &HashMap<String, Vec<String>>) -> String {
    if text.trim().is_empty() {
        return UNKNOWN.to_string();
    }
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

    claims
        .iter()
        .map(|claim| validate_one(repo, claim, facts))
        .map(|claim| match claim.evidence.first() {
            Some(reference) => format!("{} [{}]", claim.text, redact(&render(reference))),
            None => claim.text,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Toma la última cita al final de la línea, con o sin número de línea. El
/// resto se considera texto de la afirmación. Una cita inválida se deja como
/// evidencia y validate la convierte en «no lo sé».
fn parse_line(line: &str) -> (&str, Vec<EvidenceRef>) {
    // El punto final es habitual en una frase, no parte de la cita.
    let trimmed = line
        .trim()
        .trim_end_matches(|character: char| !character.is_alphanumeric() && character != ']');
    let (Some(open), true) = (trimmed.rfind('['), trimmed.ends_with(']')) else {
        return (trimmed, Vec::new());
    };
    // Solo se acepta una cita al final. Cualquier corchete anterior podría ser
    // otra cita inventada que la válida del final blanquearía.
    if trimmed[..open].contains('[') || trimmed[..open].contains(']') {
        return (trimmed, Vec::new());
    }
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

/// Palabras que no prueban nada por sí solas: aparecen en casi cualquier
/// línea y permitirían blanquear una afirmación inventada.
const STOPWORDS: &[&str] = &[
    "este", "esta", "para", "como", "todo", "solo", "desde", "cuando", "donde", "sobre", "entre",
];

fn words(text: &str) -> HashSet<String> {
    text.to_lowercase()
        .split(|character: char| !character.is_alphanumeric())
        .filter(|word| word.chars().count() >= 4 && !STOPWORDS.contains(word))
        .map(|word| word.to_string())
        .collect()
}
