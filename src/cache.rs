use crate::domain::{GitFacts, RadarCard};
use crate::errors::{LupaError, Result};
use crate::evidence::hex;
use crate::git::GitProvider;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

/// Indice pequeno: permite decidir si la ficha sirve sin llamar al extractor.
#[derive(Debug, Serialize, Deserialize)]
struct CacheIndex {
    fingerprint: String,
    head_full: String,
    dirty: bool,
}

/// Devuelve la ficha cacheada si HEAD y dirty siguen siendo los mismos.
/// Si la cache esta corrupta, se descarta y se recalcula con build.
pub fn load_or_build<F>(
    repo: &Path,
    git: &GitProvider,
    data_dir: &Path,
    build: F,
) -> Result<RadarCard>
where
    F: FnOnce() -> Result<RadarCard>,
{
    let current = git.facts()?;
    match read_cached(repo, data_dir, &current) {
        Ok(Some(card)) => return Ok(card),
        Ok(None) => {}
        Err(_) => {
            let _ = remove_index(repo, data_dir);
        }
    }
    let mut card = build()?;
    let index = index_path(repo, data_dir)?;
    save(data_dir, &card, &current, index)?;
    card.from_cache = false;
    Ok(card)
}

/// Lector directo: un JSON invalido se reporta como cache corrupta (codigo 5).
pub fn read_cached(repo: &Path, data_dir: &Path, current: &GitFacts) -> Result<Option<RadarCard>> {
    let Some(index) = read_index(repo, data_dir)? else {
        return Ok(None);
    };
    if index.head_full != current.head_full || index.dirty != current.dirty {
        return Ok(None);
    }
    let path = card_path(data_dir, &index.fingerprint);
    if !path.is_file() {
        return Ok(None);
    }
    let bytes = fs::read(&path)?;
    let mut card: RadarCard = serde_json::from_slice(&bytes)
        .map_err(|error| LupaError::CorruptCache(format!("ficha invalida: {error}")))?;
    if card.fingerprint != index.fingerprint
        || card.facts.git.head_full != current.head_full
        || card.facts.git.dirty != current.dirty
    {
        return Err(LupaError::CorruptCache(
            "ficha no coincide con el indice".to_string(),
        ));
    }
    card.from_cache = true;
    Ok(Some(card))
}

fn read_index(repo: &Path, data_dir: &Path) -> Result<Option<CacheIndex>> {
    let path = index_path(repo, data_dir)?;
    if !path.is_file() {
        return Ok(None);
    }
    let bytes = fs::read(&path)?;
    let index = serde_json::from_slice(&bytes)
        .map_err(|error| LupaError::CorruptCache(format!("indice invalido: {error}")))?;
    Ok(Some(index))
}

fn save(data_dir: &Path, card: &RadarCard, current: &GitFacts, index: PathBuf) -> Result<()> {
    fs::create_dir_all(index.parent().unwrap_or(data_dir))?;
    // La ficha ya paso por la redaccion central en build_card antes de persistirse.
    fs::write(
        card_path(data_dir, &card.fingerprint),
        serde_json::to_vec_pretty(card)?,
    )?;
    let entry = CacheIndex {
        fingerprint: card.fingerprint.clone(),
        head_full: current.head_full.clone(),
        dirty: current.dirty,
    };
    fs::write(index, serde_json::to_vec(&entry)?)?;
    Ok(())
}

fn remove_index(repo: &Path, data_dir: &Path) -> Result<()> {
    let path = index_path(repo, data_dir)?;
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}

fn cards_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("cache").join("radar")
}

fn card_path(data_dir: &Path, fingerprint: &str) -> PathBuf {
    cards_dir(data_dir).join(format!("{fingerprint}.json"))
}

fn index_dir(data_dir: &Path) -> PathBuf {
    cards_dir(data_dir).join("latest")
}

fn index_path(repo: &Path, data_dir: &Path) -> Result<PathBuf> {
    let canonical = repo
        .canonicalize()
        .map_err(|_| LupaError::InvalidRepo("no se pudo resolver el repo".to_string()))?;
    let mut hasher = Sha256::new();
    hasher.update(canonical.to_string_lossy().as_bytes());
    Ok(index_dir(data_dir).join(format!("{}.json", hex(&hasher.finalize()))))
}

#[cfg(test)]
mod tests {
    use super::{card_path, index_dir};
    use std::path::Path;

    #[test]
    fn cache_paths_live_under_data_dir() {
        let root = Path::new("data");
        assert_eq!(card_path(root, "abc"), root.join("cache/radar/abc.json"));
        assert_eq!(index_dir(root), root.join("cache/radar/latest"));
    }
}
