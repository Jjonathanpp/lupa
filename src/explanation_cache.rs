use crate::evidence::hex;
use sha2::{Digest, Sha256};

/// Stub temporal: ignora modelo y versión del prompt. El contrato debe fallar
/// para que el RED quede fijado por assertion antes de implementar la clave.
pub fn key(fingerprint: &str, dossier: &str, _model: &str, _prompt_version: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(fingerprint.as_bytes());
    hasher.update([0u8]);
    hasher.update(dossier.as_bytes());
    hex(&hasher.finalize())
}
