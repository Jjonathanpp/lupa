use crate::errors::Result;
use crate::evidence::hex;
use sha2::{Digest, Sha256};
use std::path::Path;

/// Prefijo fijo: separa este uso del resto de hashes del proyecto.
const DOMAIN: &[u8] = b"lupa-explanation-v1";

/// Stub temporal: la caché aún no guarda ni lee. El contrato debe fallar.
pub fn load(_data_dir: &Path, _key: &str) -> Result<Option<String>> {
    Ok(None)
}

/// Stub temporal: la caché aún no guarda ni lee. El contrato debe fallar.
pub fn save(_data_dir: &Path, _key: &str, _text: &str) -> Result<()> {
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
