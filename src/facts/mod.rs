mod entry;
mod license;
mod manifest;
mod readme;
mod risks;
mod tests_ci;
mod walk;

use crate::domain::{Claim, GitFacts, RepoFacts};
use crate::errors::Result;
use crate::evidence::is_valid_claim;
use std::path::Path;

pub use manifest::ManifestFacts;
pub use walk::files;

pub struct FactExtractor<'a> {
    repo: &'a Path,
}

impl<'a> FactExtractor<'a> {
    pub fn new(repo: &'a Path) -> Self {
        Self { repo }
    }

    pub fn extract(&self, git: &GitFacts) -> Result<RepoFacts> {
        let manifests = manifest::detect(self.repo)?;
        let license = license::detect(self.repo, &manifests)?;
        let languages = manifests.languages.clone();
        let entry_points = entry::detect(self.repo)?;
        let start_commands = readme::start_commands(self.repo, &manifests)?;
        let (tests_detected, ci_detected) = tests_ci::detect(self.repo)?;
        let risks = risks::detect(self.repo, &manifests)?;
        let (folder_map, key_files) = walk::describe(self.repo)?;

        let keep = |item: &Claim| is_valid_claim(self.repo, item);
        Ok(RepoFacts {
            languages: languages.into_iter().filter(&keep).collect(),
            manifests: manifests.manifests,
            license: license.filter(&keep),
            entry_points: entry_points.into_iter().filter(&keep).collect(),
            start_commands: start_commands.into_iter().filter(&keep).collect(),
            git: git.clone(),
            tests_detected: tests_detected.into_iter().filter(&keep).collect(),
            ci_detected: ci_detected.into_iter().filter(&keep).collect(),
            risks: risks
                .into_iter()
                .filter(|item| {
                    keep(&Claim {
                        text: item.message.clone(),
                        evidence: item.evidence.clone(),
                    })
                })
                .collect(),
            folder_map,
            key_files: key_files.into_iter().filter(&keep).collect(),
        })
    }
}
