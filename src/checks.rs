use crate::domain::UnifiedDiff;
use crate::errors::Result;
use crate::redaction::redact;
use std::path::Path;

/// Umbral de tamano para marcar un archivo cambiado como grande.
pub const LARGE_FILE_BYTES: u64 = 500 * 1024;

const MARKERS: &[&str] = &["TODO", "FIXME", "HACK", "XXX"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckKind {
    Secret,
    Todo,
    LargeFile,
    MissingLockfile,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckFinding {
    pub kind: CheckKind,
    pub path: String,
    pub line: Option<usize>,
    pub message: String,
}

/// Chequeos deterministas sobre un diff ya calculado.
///
/// Solo mira lineas agregadas para secretos y marcadores; los avisos de archivo
/// grande y lockfile faltante se evaluan contra el arbol de trabajo del repo.
/// Todo texto publicable pasa por `redact` para no filtrar el secreto detectado.
pub fn check_diff(repo: &Path, diff: &UnifiedDiff) -> Result<Vec<CheckFinding>> {
    let mut findings: Vec<CheckFinding> = Vec::new();

    for file in &diff.files {
        let path = redact(&file.path);

        for line in &file.lines {
            // Solo lineas agregadas: una linea de contexto tiene old_line y
            // una cabecera no tiene numero. No se usa el prefijo textual para
            // no confundir contenido que empieza con '+++' con una cabecera.
            if line.old_line.is_some() {
                continue;
            }
            let Some(content) = line.text.strip_prefix('+') else {
                continue;
            };
            let number = line.new_line;

            if redact(content) != content {
                push(
                    &mut findings,
                    CheckKind::Secret,
                    &path,
                    number,
                    format!("posible secreto en {}:{}", path, number.unwrap_or(0)),
                );
            }

            for marker in MARKERS {
                if content.contains(marker) {
                    push(
                        &mut findings,
                        CheckKind::Todo,
                        &path,
                        number,
                        format!("{marker} en {}:{}", path, number.unwrap_or(0)),
                    );
                    break;
                }
            }
        }

        if is_large(repo, &file.path) {
            push(
                &mut findings,
                CheckKind::LargeFile,
                &path,
                None,
                format!("{path} supera 500 KiB"),
            );
        }

        if let Some(lock) = missing_lockfile(repo, &file.path) {
            push(
                &mut findings,
                CheckKind::MissingLockfile,
                &path,
                None,
                format!("falta {lock} para {path}"),
            );
        }
    }

    findings.sort_by(|a, b| (&a.path, a.line, a.kind as u8).cmp(&(&b.path, b.line, b.kind as u8)));
    Ok(findings)
}

fn push(
    findings: &mut Vec<CheckFinding>,
    kind: CheckKind,
    path: &str,
    line: Option<usize>,
    message: String,
) {
    let duplicate = findings
        .iter()
        .any(|item| item.kind == kind && item.path == path && item.line == line);
    if !duplicate {
        findings.push(CheckFinding {
            kind,
            path: path.to_string(),
            line,
            message: redact(&message),
        });
    }
}

fn is_large(repo: &Path, path: &str) -> bool {
    std::fs::metadata(repo.join(path))
        .map(|meta| meta.is_file() && meta.len() > LARGE_FILE_BYTES)
        .unwrap_or(false)
}

fn missing_lockfile(repo: &Path, path: &str) -> Option<&'static str> {
    let lock = match path {
        "Cargo.toml" => "Cargo.lock",
        "package.json" => {
            let candidates = ["package-lock.json", "yarn.lock", "pnpm-lock.yaml"];
            if candidates.iter().any(|name| repo.join(name).is_file()) {
                return None;
            }
            return Some("package-lock.json");
        }
        "go.mod" => "go.sum",
        _ => return None,
    };
    if repo.join(lock).is_file() {
        None
    } else {
        Some(lock)
    }
}
