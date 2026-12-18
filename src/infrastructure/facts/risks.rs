use crate::domain::{EvidenceRef, RiskFacts, RiskKind, Severity};
use crate::errors::Result;
use crate::evidence::read_text;
use crate::facts::manifest::ManifestFacts;
use crate::facts::walk;
use crate::redaction::redact;
use std::path::Path;

const MARKERS: &[&str] = &["TODO", "FIXME", "HACK", "XXX"];
const LARGE_FILE_BYTES: u64 = 500 * 1024;
const MAX_PER_KIND: usize = 3;
const MAX_TOTAL: usize = 5;

fn risk(
    kind: RiskKind,
    message: String,
    severity: Severity,
    path: &str,
    line: Option<u32>,
) -> RiskFacts {
    RiskFacts {
        kind,
        message: redact(&message),
        severity,
        evidence: vec![EvidenceRef {
            path: path.to_string(),
            line,
        }],
    }
}

pub fn detect(repo: &Path, manifests: &ManifestFacts) -> Result<Vec<RiskFacts>> {
    let files = walk::files(repo, 4, 40)?;
    let mut found: Vec<RiskFacts> = Vec::new();

    for path in &files {
        let text = match read_text(repo, path) {
            Ok(text) => text,
            Err(_) => continue,
        };
        for (index, line) in text.lines().enumerate() {
            for marker in MARKERS {
                if line.contains(marker) {
                    let already = found
                        .iter()
                        .filter(|item| {
                            item.kind == RiskKind::Todo && item.message.starts_with(marker)
                        })
                        .count();
                    if already < MAX_PER_KIND {
                        found.push(risk(
                            RiskKind::Todo,
                            format!("{marker} en {path}:{}", index + 1),
                            Severity::Info,
                            path,
                            Some(index as u32 + 1),
                        ));
                    }
                }
            }
        }
        if let Ok(meta) = std::fs::metadata(repo.join(path)) {
            if meta.len() > LARGE_FILE_BYTES {
                found.push(risk(
                    RiskKind::LargeFile,
                    format!("{path} supera 500 KiB"),
                    Severity::Warn,
                    path,
                    Some(1),
                ));
            }
        }
    }

    for (manifest, lock) in [
        ("Cargo.toml", "Cargo.lock"),
        ("package.json", "package-lock.json"),
        ("go.mod", "go.sum"),
    ] {
        if manifests.manifests.iter().any(|item| item.path == manifest) && !repo.join(lock).exists()
        {
            found.push(risk(
                RiskKind::MissingLockfile,
                format!("falta {lock} para {manifest}"),
                Severity::Warn,
                manifest,
                Some(1),
            ));
        }
    }

    let total = found.len();
    let mut kept: Vec<RiskFacts> = found.into_iter().take(MAX_TOTAL).collect();
    if total > MAX_TOTAL {
        if let Some(last) = kept.last_mut() {
            last.message = format!("{} +{} más", last.message, total - MAX_TOTAL);
        }
    }
    Ok(kept)
}
