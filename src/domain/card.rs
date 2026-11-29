use crate::domain::{Claim, FolderNode, GitFacts, ManifestInfo, RiskFacts};
use serde::{Deserialize, Serialize};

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
