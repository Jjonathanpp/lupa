use crate::domain::{Claim, EvidenceRef, FolderNode, GitFacts, ManifestInfo, RiskFacts};
use crate::evidence::{is_safe, is_valid_claim, is_valid_evidence};
use crate::redaction::redact;
use serde::{Deserialize, Serialize};
use std::path::Path;

impl RadarCard {
    /// Copia segura para publicar o persistir. Todo texto pasa por la politica
    /// central y toda cita o ruta se descarta si no es verificable.
    pub fn redacted(&self) -> Self {
        let base = Path::new(&self.repo_id);
        Self {
            facts: self.facts.redacted(base),
            ..self.clone()
        }
    }
}

impl RepoFacts {
    fn redacted(&self, base: &Path) -> Self {
        Self {
            languages: redacted_claims(base, &self.languages),
            manifests: self
                .manifests
                .iter()
                .filter(|item| valid_manifest(base, item))
                .cloned()
                .collect(),
            license: self
                .license
                .as_ref()
                .and_then(|claim| redacted_claim(base, claim)),
            entry_points: redacted_claims(base, &self.entry_points),
            start_commands: redacted_claims(base, &self.start_commands),
            git: GitFacts {
                branch: redact(&self.git.branch),
                last_commit_subject: redact(&self.git.last_commit_subject),
                ..self.git.clone()
            },
            tests_detected: redacted_claims(base, &self.tests_detected),
            ci_detected: redacted_claims(base, &self.ci_detected),
            risks: self
                .risks
                .iter()
                .filter(|risk| valid_risk(base, risk))
                .map(|risk| RiskFacts {
                    message: redact(&risk.message),
                    evidence: risk.evidence.clone(),
                    ..risk.clone()
                })
                .collect(),
            folder_map: self
                .folder_map
                .iter()
                .filter(|node| is_safe(base, &node.path))
                .map(|node| FolderNode {
                    note: redact(&node.note),
                    ..node.clone()
                })
                .collect(),
            key_files: redacted_claims(base, &self.key_files),
        }
    }
}

fn redacted_claims(base: &Path, claims: &[Claim]) -> Vec<Claim> {
    claims
        .iter()
        .filter(|claim| is_valid_claim(base, claim))
        .map(redacted_claim_unchecked)
        .collect()
}

fn redacted_claim(base: &Path, claim: &Claim) -> Option<Claim> {
    is_valid_claim(base, claim).then(|| redacted_claim_unchecked(claim))
}

fn redacted_claim_unchecked(claim: &Claim) -> Claim {
    Claim {
        text: redact(&claim.text),
        evidence: claim.evidence.clone(),
    }
}

fn valid_manifest(base: &Path, item: &ManifestInfo) -> bool {
    is_valid_evidence(
        base,
        &EvidenceRef {
            path: item.path.clone(),
            line: Some(item.line),
        },
    )
}

fn valid_risk(base: &Path, risk: &RiskFacts) -> bool {
    !risk.evidence.is_empty()
        && risk
            .evidence
            .iter()
            .all(|reference| is_valid_evidence(base, reference))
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
