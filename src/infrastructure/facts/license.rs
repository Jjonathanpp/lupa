use crate::domain::Claim;
use crate::errors::Result;
use crate::evidence::{claim, read_text, root_file};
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
    let Some(name) = root_file(repo, CANDIDATES)? else {
        return Ok(None);
    };
    let text = read_text(repo, &name)?;
    for (index, line) in text.lines().take(5).enumerate() {
        for spdx in KNOWN_SPDX {
            if line.contains(spdx) {
                return Ok(Some(claim(*spdx, name, Some(index as u32 + 1))));
            }
        }
    }
    Ok(None)
}
