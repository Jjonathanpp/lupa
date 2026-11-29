use crate::errors::{LupaError, Result};
use std::path::Path;

/// Identidad canonica del repo, usada tambien para validar fichas cacheadas.
pub fn repo_id(repo: &Path) -> Result<String> {
    let canonical = repo
        .canonicalize()
        .map_err(|_| LupaError::InvalidRepo("no se pudo resolver el repo".to_string()))?;
    Ok(normalize_text(&canonical.to_string_lossy()))
}

/// La spec pide la ruta canonica normalizada con /, sin el prefijo de Windows
/// y sin barras finales. El canonico ya resolvio los .. antes de llegar aqui.
pub fn normalize_text(text: &str) -> String {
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
    use super::{normalize_text, repo_id};
    use std::path::Path;

    #[test]
    fn repo_id_rejects_paths_that_cannot_be_canonicalized() {
        assert!(repo_id(Path::new("no-existe-lupa")).is_err());
    }

    #[test]
    fn normalize_text_handles_unc_and_trailing_slash() {
        assert_eq!(normalize_text(r"\\?\UNC\server\share\"), "//server/share");
        assert_eq!(normalize_text(r"C:\repo\"), "C:/repo");
    }
}
