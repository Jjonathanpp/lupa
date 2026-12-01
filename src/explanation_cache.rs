use crate::errors::{LupaError, Result};
use crate::evidence::hex;
use sha2::{Digest, Sha256};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// Prefijo fijo: separa este uso del resto de hashes del proyecto.
const DOMAIN: &[u8] = b"lupa-explanation-v1";

/// Una explicación nunca supera este tamaño en la caché local.
const MAX_EXPLANATION_BYTES: usize = 1_000_000;

/// Texto fijo para no filtrar rutas ni contenido del repo.
fn invalid_explanation() -> LupaError {
    LupaError::CorruptCache("explicación inválida".to_string())
}

/// Solo acepta la salida de `key`: 64 hex minúsculas. Así ninguna clave
/// puede traversar directorios ni escapar de `cache/explanation`.
fn is_safe_key(key: &str) -> bool {
    key.len() == 64
        && key
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn explanation_path(data_dir: &Path, key: &str) -> Result<PathBuf> {
    if !is_safe_key(key) {
        return Err(invalid_explanation());
    }
    Ok(data_dir
        .join("cache")
        .join("explanation")
        .join(format!("{key}.txt")))
}

/// Comprueba que un directorio de la caché sea normal. Un junction o enlace
/// en `cache` o `cache/explanation` sacaría la lectura o la escritura de
/// `data_dir`, así que se rechaza antes de crear o abrir archivos.
fn ensure_plain_directory(path: &Path, missing_is_ok: bool) -> Result<()> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() => Err(invalid_explanation()),
        Ok(metadata) if metadata.is_dir() => Ok(()),
        Ok(_) => Err(invalid_explanation()),
        Err(error) if missing_is_ok && error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}

/// Valida los dos directorios intermedios de la caché, antes y después de
/// crearlos. Nunca acepta enlaces, aunque el archivo final parezca regular.
fn ensure_cache_directories(data_dir: &Path, missing_is_ok: bool) -> Result<()> {
    let cache = data_dir.join("cache");
    ensure_plain_directory(&cache, missing_is_ok)?;
    ensure_plain_directory(&cache.join("explanation"), missing_is_ok)
}

/// Comprueba que la entrada exista y sea un archivo normal, nunca un enlace.
/// Un enlace podría sacar la lectura o la escritura de `data_dir`.
fn existing_regular_file(path: &Path) -> Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() => Err(invalid_explanation()),
        Ok(metadata) if metadata.is_file() => Ok(true),
        Ok(_) => Err(invalid_explanation()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error.into()),
    }
}

/// Mide el archivo antes de leerlo. Así un contenido corrupto no puede
/// obligar a reservar toda la memoria antes de rechazarlo.
fn read_explanation_file(path: &Path) -> Result<Vec<u8>> {
    let length = fs::metadata(path)?.len();
    if length > MAX_EXPLANATION_BYTES as u64 {
        return Err(invalid_explanation());
    }
    let bytes = fs::read(path)?;
    if bytes.len() > MAX_EXPLANATION_BYTES {
        return Err(invalid_explanation());
    }
    Ok(bytes)
}

/// Devuelve la explicación guardada solo si la clave es segura, los directorios
/// son normales, el archivo es regular, el tamaño es válido y el contenido es
/// UTF-8. Un archivo ausente es un miss normal; cualquier otra anomalía falla
/// cerrado.
pub fn load(data_dir: &Path, key: &str) -> Result<Option<String>> {
    let path = explanation_path(data_dir, key)?;
    ensure_cache_directories(data_dir, true)?;
    if !existing_regular_file(&path)? {
        return Ok(None);
    }
    let bytes = read_explanation_file(&path)?;
    let text = String::from_utf8(bytes).map_err(|_| invalid_explanation())?;
    Ok(Some(text))
}

/// Guarda una explicación bajo su clave. Rechaza claves inseguras, tamaños
/// desproporcionados y destinos que no sean archivos normales.
pub fn save(data_dir: &Path, key: &str, text: &str) -> Result<()> {
    if text.len() > MAX_EXPLANATION_BYTES {
        return Err(LupaError::CorruptCache(
            "explicación demasiado larga".to_string(),
        ));
    }
    let path = explanation_path(data_dir, key)?;
    ensure_cache_directories(data_dir, true)?;
    existing_regular_file(&path)?;
    let parent = path.parent().unwrap_or(data_dir);
    fs::create_dir_all(parent)?;
    ensure_cache_directories(data_dir, false)?;
    fs::write(path, text.as_bytes())?;
    Ok(())
}

/// Clave estable de la caché de explicación. Incluye huella del repo, dossier,
/// modelo y versión del prompt. Cada campo lleva su longitud en big-endian para
/// que dos tuple distintos no puedan producir la misma concatenación.
/// La salida es siempre hex minúsculo de 64 caracteres, sin rutas ni datos.
pub fn key(fingerprint: &str, dossier: &str, model: &str, prompt_version: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(DOMAIN);
    for field in [fingerprint, dossier, model, prompt_version] {
        hasher.update((field.len() as u64).to_be_bytes());
        hasher.update(field.as_bytes());
    }
    hex(&hasher.finalize())
}

#[cfg(test)]
mod tests {
    use super::{is_safe_key, read_explanation_file, MAX_EXPLANATION_BYTES};

    #[test]
    fn safe_key_only_accepts_fixed_lowercase_hex() {
        assert!(is_safe_key(&"a".repeat(64)));
        assert!(is_safe_key(&"9f".repeat(32)));
        assert!(!is_safe_key(&"A".repeat(64)));
        assert!(!is_safe_key(&"a".repeat(63)));
        assert!(!is_safe_key("../../escape"));
    }

    #[test]
    fn explanation_limit_is_one_megabyte() {
        assert_eq!(MAX_EXPLANATION_BYTES, 1_000_000);
    }

    #[test]
    fn oversized_cached_file_is_rejected_before_reading() {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("lupa-explanation-size-{unique}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("oversized.txt");
        let file = std::fs::File::create(&path).unwrap();
        file.set_len(MAX_EXPLANATION_BYTES as u64 + 1).unwrap();

        let error = read_explanation_file(&path).unwrap_err();

        assert_eq!(error.to_string(), "caché corrupta: explicación inválida");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
