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

/// La spec pide la ruta canonica normalizada con /, sin el prefijo de Windows
/// y sin .. ni barras finales.
fn normalize(repo: &Path) -> String {
    let canonical = repo.canonicalize().unwrap_or_else(|_| repo.to_path_buf());
    let lossy = canonical.to_string_lossy();
    let stripped = lossy.strip_prefix("\\\\?\\").unwrap_or(lossy.as_ref());
    stripped
        .replace('\\', "/")
        .trim_end_matches('/')
        .to_string()
}
