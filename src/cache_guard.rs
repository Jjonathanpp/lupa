use crate::errors::Result;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

/// Indica si `path` es un directorio normal. Rechaza symlinks y junctions,
/// porque ambos sacarían la caché de `data_dir`. Un destino ausente solo es
/// aceptable cuando el llamador permite crearlo después.
pub fn is_plain_directory(path: &Path, missing_is_ok: bool) -> Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() => Ok(false),
        Ok(metadata) if metadata.is_dir() => Ok(true),
        Ok(_) => Ok(false),
        Err(error) if missing_is_ok && error.kind() == ErrorKind::NotFound => Ok(true),
        Err(error) => Err(error.into()),
    }
}
