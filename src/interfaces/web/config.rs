use crate::errors::{LupaError, Result};
use std::env;
use std::path::{Path, PathBuf};

pub const DEFAULT_PORT: u16 = 7878;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebConfig {
    pub repo: PathBuf,
    pub port: u16,
    pub data_dir: PathBuf,
}

/// Directorio por defecto, fuera del repo: no se crea aquí, solo se propone.
pub fn platform_data_dir() -> Option<PathBuf> {
    if let Some(value) = env::var_os("LOCALAPPDATA") {
        return Some(PathBuf::from(value).join("lupa"));
    }
    if let Some(value) = env::var_os("XDG_DATA_HOME") {
        return Some(PathBuf::from(value).join("lupa"));
    }
    env::var_os("HOME").map(|home| {
        PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("lupa")
    })
}

/// Prioridad: override explícito, variable de entorno, directorio de plataforma.
/// Falla cerrado si no hay ninguno o si el resultado cae dentro del repo.
pub fn resolve_data_dir(
    repo: &Path,
    explicit: Option<&Path>,
    env_dir: Option<&Path>,
    platform_dir: Option<&Path>,
) -> Result<PathBuf> {
    let chosen = explicit
        .or(env_dir)
        .or(platform_dir)
        .ok_or_else(|| LupaError::InvalidConfig("sin directorio de datos".to_string()))?;
    if chosen.as_os_str().is_empty() {
        return Err(LupaError::InvalidConfig(
            "directorio de datos vacío".to_string(),
        ));
    }

    let absolute = if chosen.is_absolute() {
        chosen.to_path_buf()
    } else {
        env::current_dir()?.join(chosen)
    };
    let repo_root = repo
        .canonicalize()
        .map_err(|_| LupaError::InvalidRepo("no se pudo resolver el repo".to_string()))?;
    let data_root = nearest_existing(&absolute)?;
    if data_root.starts_with(&repo_root) {
        return Err(LupaError::InvalidConfig(
            "el directorio de datos no puede estar dentro del repo".to_string(),
        ));
    }
    Ok(absolute)
}

fn nearest_existing(path: &Path) -> Result<PathBuf> {
    let mut candidate = path;
    loop {
        match candidate.canonicalize() {
            Ok(full) => return Ok(full),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
        candidate = candidate.parent().ok_or_else(|| {
            LupaError::InvalidConfig("sin directorio de datos válido".to_string())
        })?;
    }
}

#[cfg(test)]
mod tests {
    use super::nearest_existing;
    use std::path::Path;

    #[test]
    fn nearest_existing_walks_up_from_a_missing_child() {
        let root = std::env::temp_dir();
        let resolved = nearest_existing(&root.join("lupa-no-existe").join("cache")).unwrap();
        assert_eq!(resolved, root.canonicalize().unwrap());
    }

    #[test]
    fn default_port_is_loopback_friendly() {
        assert_eq!(super::DEFAULT_PORT, 7878);
        assert!(Path::new(".").is_dir());
    }
}
