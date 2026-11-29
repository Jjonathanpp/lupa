use crate::domain::Claim;
use crate::errors::Result;
use crate::evidence::{claim, read_text};
use crate::facts::manifest::{ManifestFacts, KNOWN_SPDX};
use std::path::Path;

const CANDIDATES: &[&str] = &[
    "LICENSE",
    "LICENSE.txt",
    "LICENSE.md",
    "COPYING",
    "COPYING.txt",
];

pub fn detect(repo: &Path, manifests: &ManifestFacts) -> Result<Option<Claim>> {
    if let Some(license) = manifests.license.clone() {
        return Ok(Some(license));
    }
    let names: Vec<String> = std::fs::read_dir(repo)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            CANDIDATES
                .iter()
                .any(|candidate| candidate.eq_ignore_ascii_case(&name))
                .then_some(name)
        })
        .collect();
    for name in names {
        let text = read_text(repo, &name)?;
        for (index, line) in text.lines().take(5).enumerate() {
            for spdx in KNOWN_SPDX {
                if line.contains(spdx) {
                    return Ok(Some(claim(*spdx, name, Some(index as u32 + 1))));
                }
            }
        }
    }
    Ok(None)
}
