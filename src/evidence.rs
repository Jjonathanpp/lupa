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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_valid_claim_rejects_empty_evidence_out_of_repo_paths_and_missing_lines() {
        let dir = std::env::temp_dir().join(format!("lupa-claim-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("README.md"), "one line\n").unwrap();

        assert!(!is_valid_claim(&dir, &Claim { text: "x".into(), evidence: vec![] }));
        assert!(!is_valid_claim(&dir, &claim("x", "../secret.txt", Some(1))));
        assert!(!is_valid_claim(&dir, &claim("x", "README.md", Some(99))));
        assert!(is_valid_claim(&dir, &claim("x", "README.md", Some(1))));

        std::fs::remove_dir_all(&dir).ok();
    }
}
