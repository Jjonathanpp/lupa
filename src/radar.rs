use crate::domain::RadarCard;
use crate::errors::{LupaError, Result};
use crate::facts::FactExtractor;
use crate::fingerprint::compute_fingerprint;
use crate::git::GitProvider;
use std::path::Path;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

pub fn build_card(repo: &Path, git: &GitProvider) -> Result<RadarCard> {
    let git_facts = git.facts()?;
    let head_full = git_facts.head_full.clone();
    let dirty = git_facts.dirty;
    let facts = FactExtractor::new(repo).extract(&git_facts)?;
    let fingerprint = compute_fingerprint(repo, &facts, &head_full, dirty)?;
    let generated_at = OffsetDateTime::now_utc()
        .format(&Rfc3339)
        .map_err(|error| LupaError::InvalidConfig(error.to_string()))?;
    Ok(RadarCard {
        repo_id: normalize(repo),
        fingerprint,
        generated_at,
        from_cache: false,
        facts,
    })
}

fn normalize(repo: &Path) -> String {
    repo.to_string_lossy()
        .replace('\\', "/")
        .trim_end_matches('/')
        .to_string()
}
