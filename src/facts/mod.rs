mod entry;
mod license;
mod manifest;
mod readme;
mod risks;
mod tests_ci;
mod walk;

use crate::domain::{GitFacts, RepoFacts};
use crate::errors::Result;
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
        Ok(RepoFacts {
            languages,
            manifests: manifests.manifests,
            license,
            entry_points,
            start_commands,
            git: git.clone(),
            tests_detected,
            ci_detected,
            risks,
            folder_map,
            key_files,
        })
    }
}
