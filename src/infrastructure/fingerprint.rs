use crate::domain::RepoFacts;
use crate::errors::{LupaError, Result};
use crate::evidence::{hex, is_safe, root_file};
use sha2::{Digest, Sha256};
use std::path::Path;

const README: &[&str] = &["README", "README.md", "README.txt", "README.rst"];
const LICENSE: &[&str] = &[
    "LICENSE",
    "LICENSE.txt",
    "LICENSE.md",
    "COPYING",
    "COPYING.txt",
];

pub fn compute_fingerprint(
    repo: &Path,
    facts: &RepoFacts,
    head_full: &str,
    dirty: bool,
) -> Result<String> {
    let mut paths: Vec<String> = facts
        .manifests
        .iter()
        .map(|item| item.path.clone())
        .chain(facts.languages.iter().flat_map(evidence_paths))
        .chain(facts.license.iter().flat_map(evidence_paths))
        .chain(facts.entry_points.iter().flat_map(evidence_paths))
        .chain(facts.ci_detected.iter().flat_map(evidence_paths))
        .collect();
    for candidates in [README, LICENSE] {
        if let Some(name) = root_file(repo, candidates)? {
            paths.push(name);
        }
    }
    paths.sort();
    paths.dedup();

    let mut hasher = Sha256::new();
    hasher.update(b"lupa-radar-v1");
    hasher.update([0u8]);
    hasher.update(head_full.as_bytes());
    hasher.update([0u8]);
    hasher.update(if dirty { b"1" } else { b"0" });
    hasher.update([0u8]);
    for path in paths {
        if !is_safe(repo, &path) {
            continue;
        }
        let full = repo.join(&path);
        if !std::fs::metadata(&full)?.is_file() {
            return Err(LupaError::InvalidRepo("evidencia no legible".to_string()));
        }
        let content = std::fs::read(&full)?;
        let mut file_hasher = Sha256::new();
        file_hasher.update(path.as_bytes());
        file_hasher.update([0u8]);
        file_hasher.update(&content);
        hasher.update(file_hasher.finalize());
    }
    Ok(hex(&hasher.finalize()))
}

fn evidence_paths(claim: &crate::domain::Claim) -> impl Iterator<Item = String> + '_ {
    claim.evidence.iter().map(|item| item.path.clone())
}
