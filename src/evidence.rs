use crate::domain::{Claim, EvidenceRef};
use crate::errors::{LupaError, Result};
use crate::redaction::redact;
use std::fmt::Write as _;
use std::path::{Component, Path};

pub fn claim(text: impl Into<String>, path: impl Into<String>, line: Option<u32>) -> Claim {
    let text = text.into();
    Claim {
        text: redact(&text),
        evidence: vec![EvidenceRef {
            path: path.into(),
            line,
        }],
    }
}

pub fn render(reference: &EvidenceRef) -> String {
    match reference.line {
        Some(line) => format!("{}:{}", reference.path, line),
        None => reference.path.clone(),
    }
}

/// Devuelve el primer nombre de la raiz que coincide exactamente (sin importar
/// mayusculas) con uno de los candidatos. No acepta prefijos como README.cache.
pub fn root_file(repo: &Path, candidates: &[&str]) -> Option<String> {
    let entries = std::fs::read_dir(repo).ok()?;
    let mut found: Vec<(usize, String)> = Vec::new();
    for entry in entries.filter_map(|entry| entry.ok()) {
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if !kind.is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        if let Some(rank) = candidates
            .iter()
            .position(|candidate| name.eq_ignore_ascii_case(candidate))
        {
            found.push((rank, name));
        }
    }
    found.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    found.into_iter().next().map(|(_, name)| name)
}

/// Una cita es segura solo si la ruta es relativa, no traversa y ambos extremos
/// (repo y destino) se pueden canonicizar. Si no se puede probar, se descarta.
pub fn is_safe(repo: &Path, relative: &str) -> bool {
    let path = Path::new(relative);
    if path.as_os_str().is_empty() || path.is_absolute() {
        return false;
    }
    let escapes = path.components().any(|part| {
        matches!(
            part,
            Component::ParentDir | Component::RootDir | Component::Prefix(_) | Component::CurDir
        )
    });
    if escapes {
        return false;
    }
    let Ok(base) = repo.canonicalize() else {
        return false;
    };
    let Ok(full) = repo.join(path).canonicalize() else {
        return false;
    };
    full.starts_with(&base) && full != base
}

/// Una cita publicable debe ser relativa, estar dentro del repo y, si marca
/// linea, que la linea exista. No se fia del contenido del JSON de entrada.
pub fn is_valid_evidence(repo: &Path, reference: &EvidenceRef) -> bool {
    if !is_safe(repo, &reference.path) {
        return false;
    }
    let full = repo.join(&reference.path);
    match reference.line {
        Some(line) => {
            if line == 0 {
                return false;
            }
            let Ok(text) = std::fs::read_to_string(&full) else {
                return false;
            };
            text.lines().count() >= line as usize
        }
        None => full.exists(),
    }
}

/// Toda Claim publicada debe tener evidencia verificable y lineas existentes.
pub fn is_valid_claim(repo: &Path, item: &Claim) -> bool {
    !item.evidence.is_empty()
        && item
            .evidence
            .iter()
            .all(|reference| is_valid_evidence(repo, reference))
}

pub fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .fold(String::with_capacity(bytes.len() * 2), |mut out, byte| {
            let _ = write!(out, "{byte:02x}");
            out
        })
}

pub fn read_text(repo: &Path, relative: &str) -> Result<String> {
    if !is_safe(repo, relative) {
        return Err(LupaError::InvalidRepo(format!(
            "cita no verificable: {relative}"
        )));
    }
    let bytes = std::fs::read(repo.join(relative))?;
    Ok(String::from_utf8(bytes)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_valid_claim_rejects_empty_evidence_out_of_repo_paths_and_missing_lines() {
        let dir = std::env::temp_dir().join(format!("lupa-claim-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("README.md"), "one line\n").unwrap();

        assert!(!is_valid_claim(
            &dir,
            &Claim {
                text: "x".into(),
                evidence: vec![]
            }
        ));
        assert!(!is_valid_claim(&dir, &claim("x", "../secret.txt", Some(1))));
        assert!(!is_valid_claim(&dir, &claim("x", "README.md", Some(99))));
        assert!(is_valid_claim(&dir, &claim("x", "README.md", Some(1))));

        std::fs::remove_dir_all(&dir).ok();
    }
}
