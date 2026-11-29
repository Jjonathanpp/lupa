use crate::domain::{Claim, FolderNode, GitFacts, ManifestInfo, RiskFacts};
use crate::evidence::is_safe;
use crate::redaction::redact;
use serde::{Deserialize, Serialize};
use std::path::Path;

impl RadarCard {
    /// Copia segura para publicar o persistir. El texto pasa por la politica
    /// central y las rutas de la ficha se descartan si no son verificables.
    pub fn redacted(&self) -> Self {
        let mut clean = self.clone();
        let base = Path::new(&clean.repo_id);
        for claim in clean
            .facts
            .languages
            .iter_mut()
            .chain(clean.facts.license.iter_mut())
            .chain(clean.facts.entry_points.iter_mut())
            .chain(clean.facts.start_commands.iter_mut())
            .chain(clean.facts.tests_detected.iter_mut())
            .chain(clean.facts.ci_detected.iter_mut())
            .chain(clean.facts.key_files.iter_mut())
        {
            claim.text = redact(&claim.text);
        }
        for risk in &mut clean.facts.risks {
            risk.message = redact(&risk.message);
        }
        clean.facts.git.branch = redact(&clean.facts.git.branch);
        clean.facts.git.last_commit_subject = redact(&clean.facts.git.last_commit_subject);
        clean
            .facts
            .folder_map
            .retain(|node| is_safe(base, &node.path));
        for node in &mut clean.facts.folder_map {
            node.note = redact(&node.note);
        }
        clean
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RadarCard {
    pub repo_id: String,
    pub fingerprint: String,
    pub generated_at: String,
    pub from_cache: bool,
    pub facts: RepoFacts,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepoFacts {
    pub languages: Vec<Claim>,
    pub manifests: Vec<ManifestInfo>,
    pub license: Option<Claim>,
    pub entry_points: Vec<Claim>,
    pub start_commands: Vec<Claim>,
    pub git: GitFacts,
    pub tests_detected: Vec<Claim>,
    pub ci_detected: Vec<Claim>,
    pub risks: Vec<RiskFacts>,
    pub folder_map: Vec<FolderNode>,
    pub key_files: Vec<Claim>,
}
