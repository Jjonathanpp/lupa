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
        repo_id: normalize(repo)?,
        fingerprint,
        generated_at,
        from_cache: false,
        facts,
    })
}

/// Identidad canonica del repo, usada tambien para validar fichas cacheadas.
pub(crate) fn repo_id(repo: &Path) -> Result<String> {
    normalize(repo)
}

/// La spec pide la ruta canonica normalizada con /, sin el prefijo de Windows
/// y sin .. ni barras finales.
fn normalize(repo: &Path) -> Result<String> {
    let canonical = repo
        .canonicalize()
        .map_err(|_| LupaError::InvalidRepo("no se pudo resolver el repo".to_string()))?;
    Ok(normalize_text(&canonical.to_string_lossy()))
}

pub(crate) fn normalize_text(text: &str) -> String {
    let stripped = if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
        format!("//{rest}")
    } else {
        text.strip_prefix(r"\\?\").unwrap_or(text).to_string()
    };
    stripped
        .replace('\\', "/")
        .trim_end_matches('/')
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::{normalize, normalize_text};
    use std::path::Path;

    #[test]
    fn normalize_rejects_paths_that_cannot_be_canonicalized() {
        assert!(normalize(Path::new("no-existe-lupa")).is_err());
    }

    #[test]
    fn normalize_text_handles_unc_and_trailing_slash() {
        assert_eq!(normalize_text(r"\\?\UNC\server\share\"), "//server/share");
        assert_eq!(normalize_text(r"C:\repo\"), "C:/repo");
    }
}
