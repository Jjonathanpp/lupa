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

/// Indica si `path` es un archivo normal, o no existe. Rechaza symlinks y
/// junctions; un enlace duro no se puede distinguir con la API estable, así
/// que la escritura se protege con `write_atomic`.
pub fn is_plain_file(path: &Path) -> Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() => Ok(false),
        Ok(metadata) if metadata.is_file() => Ok(true),
        Ok(_) => Ok(false),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(true),
        Err(error) => Err(error.into()),
    }
}

/// Escribe `bytes` creando un archivo nuevo en el mismo directorio y
/// renombrándolo encima del destino. El renombrado reemplaza la entrada del
/// directorio, así que un enlace duro o symlink plantado en `path` nunca
/// redirige la escritura fuera de `data_dir`.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    use std::io::Write;

    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let mut attempt = 0u16;
    loop {
        let temp = parent.join(format!(".lupa-{}-{attempt}.tmp", std::process::id()));
        let mut file = match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)
        {
            Ok(file) => file,
            Err(error) if error.kind() == ErrorKind::AlreadyExists && attempt < 1000 => {
                attempt += 1;
                continue;
            }
            Err(error) => return Err(error.into()),
        };
        if let Err(error) = file.write_all(bytes) {
            drop(file);
            let _ = fs::remove_file(&temp);
            return Err(error.into());
        }
        drop(file);
        if let Err(error) = fs::rename(&temp, path) {
            let _ = fs::remove_file(&temp);
            return Err(error.into());
        }
        return Ok(());
    }
}
