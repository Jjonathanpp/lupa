use crate::domain::RepoFacts;
use crate::errors::Result;
use crate::evidence::hex;
use sha2::{Digest, Sha256};
use std::path::Path;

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
        .chain(facts.start_commands.iter().flat_map(evidence_paths))
        .chain(facts.ci_detected.iter().flat_map(evidence_paths))
        .collect();
    for prefix in ["README", "LICENSE"] {
        if let Some(name) = root_named(repo, prefix) {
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
        let content = std::fs::read(repo.join(&path)).unwrap_or_default();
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

fn root_named(repo: &Path, prefix: &str) -> Option<String> {
    std::fs::read_dir(repo)
        .ok()?
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            name.to_ascii_lowercase()
                .starts_with(prefix)
                .then_some(name)
        })
        .min()
}
