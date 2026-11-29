use crate::domain::{Claim, EvidenceRef};
use crate::errors::{LupaError, Result};
use std::fmt::Write as _;
use std::path::{Component, Path};

pub fn claim(text: impl Into<String>, path: impl Into<String>, line: Option<u32>) -> Claim {
    Claim {
        text: text.into(),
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

pub fn is_safe(repo: &Path, relative: &str) -> bool {
    let path = Path::new(relative);
    if path.is_absolute() {
        return false;
    }
    let escapes = path.components().any(|part| {
        matches!(
            part,
            Component::ParentDir | Component::RootDir | Component::Prefix(_)
        )
    });
    if escapes {
        return false;
    }
    let base = repo.canonicalize().unwrap_or_else(|_| repo.to_path_buf());
    match repo.join(path).canonicalize() {
        Ok(full) => full.starts_with(base),
        Err(_) => true,
    }
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::with_capacity(bytes.len() * 2), |mut out, byte| {
        let _ = write!(out, "{byte:02x}");
        out
    })
}

pub fn read_text(repo: &Path, relative: &str) -> Result<String> {
    if !is_safe(repo, relative) {
        return Err(LupaError::InvalidRepo(format!("ruta fuera del repo: {relative}")));
    }
    let bytes = std::fs::read(repo.join(relative))?;
    Ok(String::from_utf8(bytes)?)
}
