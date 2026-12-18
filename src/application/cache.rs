use crate::domain::{GitFacts, RadarCard};
use crate::errors::{LupaError, Result};
use crate::evidence::hex;
use crate::fingerprint::compute_fingerprint;
use crate::git::GitProvider;
use crate::repo::repo_id;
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

/// Devuelve la ficha cacheada solo si el repo, el git y el contenido siguen
/// siendo los mismos. Un indice corrupto se descarta; un error de I/O se
/// propaga para no disfrazarlo de miss.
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
        Err(LupaError::CorruptCache(_)) => remove_index(repo, data_dir)?,
        Err(error) => return Err(error),
    }
    let card = RadarCard {
        from_cache: false,
        ..build()?.redacted()
    };
    let index = index_path(repo, data_dir)?;
    save(data_dir, &card, &current, index)?;
    Ok(card)
}

/// Texto fijo: un enlace en la caché radar nunca debe sacar la lectura ni
/// la escritura de `data_dir`.
fn cache_unavailable() -> LupaError {
    LupaError::CorruptCache("caché no disponible".to_string())
}

/// Rechaza enlaces en `cache`, `cache/radar` y `cache/radar/latest`.
fn ensure_cache_dirs(data_dir: &Path, missing_is_ok: bool) -> Result<()> {
    for path in [
        data_dir.join("cache"),
        data_dir.join("cache").join("radar"),
        data_dir.join("cache").join("radar").join("latest"),
    ] {
        if !crate::cache_guard::is_plain_directory(&path, missing_is_ok)? {
            return Err(cache_unavailable());
        }
    }
    Ok(())
}

/// Lector directo: valida identidad, git, contenido y redaccion antes de servir.
pub fn read_cached(repo: &Path, data_dir: &Path, current: &GitFacts) -> Result<Option<RadarCard>> {
    ensure_cache_dirs(data_dir, true)?;
    let Some(index) = read_index(repo, data_dir)? else {
        return Ok(None);
    };
    if index.head_full != current.head_full || index.dirty != current.dirty {
        return Ok(None);
    }
    let path = safe_card_path(data_dir, &index.fingerprint)?;
    if !path.is_file() {
        return Ok(None);
    }
    if !crate::cache_guard::is_plain_file(&path)? {
        return Err(cache_unavailable());
    }
    let bytes = fs::read(&path)?;
    let mut card: RadarCard = serde_json::from_slice(&bytes)
        .map_err(|_| LupaError::CorruptCache("ficha invalida".to_string()))?;
    if card.fingerprint != index.fingerprint {
        return Err(LupaError::CorruptCache(
            "ficha no coincide con el indice".to_string(),
        ));
    }
    if card.repo_id != repo_id(repo)? {
        return Err(LupaError::CorruptCache("ficha de otro repo".to_string()));
    }
    if card.facts.git != *current {
        return Err(LupaError::CorruptCache(
            "git de la ficha no coincide".to_string(),
        ));
    }
    let actual = compute_fingerprint(repo, &card.facts, &current.head_full, current.dirty)?;
    if actual != card.fingerprint {
        return Ok(None);
    }
    if card != card.redacted() {
        return Err(LupaError::CorruptCache("ficha no redactada".to_string()));
    }
    card.from_cache = true;
    Ok(Some(card))
}

fn read_index(repo: &Path, data_dir: &Path) -> Result<Option<CacheIndex>> {
    let path = index_path(repo, data_dir)?;
    if !crate::cache_guard::is_plain_file(&path)? {
        return Err(cache_unavailable());
    }
    if !path.exists() {
        return Ok(None);
    }
    let bytes = fs::read(&path)?;
    let index = serde_json::from_slice(&bytes)
        .map_err(|_| LupaError::CorruptCache("indice invalido".to_string()))?;
    Ok(Some(index))
}

fn save(data_dir: &Path, card: &RadarCard, git: &GitFacts, index: PathBuf) -> Result<()> {
    let path = safe_card_path(data_dir, &card.fingerprint)?;
    ensure_cache_dirs(data_dir, true)?;
    fs::create_dir_all(path.parent().unwrap_or(data_dir))?;
    fs::create_dir_all(index.parent().unwrap_or(data_dir))?;
    ensure_cache_dirs(data_dir, false)?;
    if !crate::cache_guard::is_plain_file(&path)? || !crate::cache_guard::is_plain_file(&index)? {
        return Err(cache_unavailable());
    }
    let clean = card.redacted();
    crate::cache_guard::write_atomic(&path, &serde_json::to_vec_pretty(&clean)?)?;
    let entry = CacheIndex {
        fingerprint: clean.fingerprint.clone(),
        head_full: git.head_full.clone(),
        dirty: git.dirty,
    };
    crate::cache_guard::write_atomic(&index, &serde_json::to_vec(&entry)?)?;
    Ok(())
}

fn remove_index(repo: &Path, data_dir: &Path) -> Result<()> {
    ensure_cache_dirs(data_dir, true)?;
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

/// Solo acepta la huella que produce compute_fingerprint: 64 hex minusculas.
/// Asi ningun valor leido del indice puede traversar o escapar de cache/radar.
fn safe_card_path(data_dir: &Path, fingerprint: &str) -> Result<PathBuf> {
    let valid = fingerprint.len() == 64
        && fingerprint
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
    if !valid {
        return Err(LupaError::CorruptCache(
            "fingerprint de ficha invalido".to_string(),
        ));
    }
    Ok(card_path(data_dir, fingerprint))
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
    use super::{card_path, index_dir, safe_card_path};
    use std::path::Path;

    #[test]
    fn cache_paths_live_under_data_dir() {
        let root = Path::new("data");
        assert_eq!(card_path(root, "abc"), root.join("cache/radar/abc.json"));
        assert_eq!(index_dir(root), root.join("cache/radar/latest"));
    }

    #[test]
    fn safe_card_path_rejects_traversal_and_absolute_fingerprints() {
        let root = Path::new("data");
        assert!(safe_card_path(root, "../../escape").is_err());
        assert!(safe_card_path(root, "C:/escape").is_err());
        assert!(safe_card_path(root, &"a".repeat(64)).is_ok());
    }
}
