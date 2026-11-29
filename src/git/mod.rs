use crate::domain::GitFacts;
use crate::errors::{LupaError, Result};
use crate::redaction::redact;
use std::path::{Path, PathBuf};
use std::process::Command;

/// El binario de git por defecto es git. LUPA_GIT_BIN solo acepta un nombre
/// simple o una ruta absoluta: es decision del operador, nunca del repo leido.
pub fn resolve_binary() -> Result<String> {
    let binary = std::env::var("LUPA_GIT_BIN").unwrap_or_else(|_| "git".to_string());
    if binary.is_empty() || binary.contains("..") {
        return Err(LupaError::InvalidConfig(
            "LUPA_GIT_BIN invalido".to_string(),
        ));
    }
    let path = Path::new(&binary);
    if path.is_absolute() {
        return path
            .canonicalize()
            .map(|full| full.to_string_lossy().into_owned())
            .map_err(|_| {
                LupaError::InvalidConfig("no se pudo resolver el binario git".to_string())
            });
    }
    if path.components().count() > 1 {
        return Err(LupaError::InvalidConfig(
            "LUPA_GIT_BIN debe ser un nombre simple o una ruta absoluta".to_string(),
        ));
    }
    resolve_from_path(&binary)
}

/// Busca el binario solo en entradas absolutas de PATH. El directorio actual
/// se excluye: un repo no confiable podria colocar ahi un git.cmd senuelo.
fn resolve_from_path(name: &str) -> Result<String> {
    let current = std::env::current_dir()
        .ok()
        .and_then(|path| path.canonicalize().ok());
    let path_var = std::env::var_os("PATH").unwrap_or_default();
    let mut names = vec![name.to_string()];
    if cfg!(windows) {
        names.extend([
            format!("{name}.exe"),
            format!("{name}.com"),
            format!("{name}.cmd"),
            format!("{name}.bat"),
        ]);
    }
    for directory in std::env::split_paths(&path_var) {
        if !directory.is_absolute() {
            continue;
        }
        let directory = match directory.canonicalize() {
            Ok(path) => path,
            Err(_) => continue,
        };
        if current.as_ref() == Some(&directory) {
            continue;
        }
        for name in &names {
            let candidate = directory.join(name);
            if candidate.is_file() {
                return candidate
                    .canonicalize()
                    .map(|full| full.to_string_lossy().into_owned())
                    .map_err(|_| {
                        LupaError::InvalidConfig("no se pudo resolver el binario git".to_string())
                    });
            }
        }
    }
    Err(LupaError::InvalidConfig(
        "no se encontro git en PATH".to_string(),
    ))
}

pub struct GitProvider {
    repo: PathBuf,
    binary: String,
}

impl GitProvider {
    pub fn new(repo: &Path) -> Result<Self> {
        if !repo.is_dir() {
            return Err(LupaError::InvalidRepo("no es un directorio".to_string()));
        }
        let binary = resolve_binary()?;
        let version = Command::new(&binary)
            .arg("--version")
            .output()
            .map_err(|_| LupaError::GitUnavailable("no se pudo ejecutar git".to_string()))?;
        if !version.status.success() {
            return Err(LupaError::GitUnavailable("git --version fallo".to_string()));
        }
        let root = repo
            .canonicalize()
            .map_err(|_| LupaError::InvalidRepo("no se pudo resolver el repo".to_string()))?;
        let provider = Self { repo: root, binary };
        provider
            .run(&["rev-parse", "--git-dir"])
            .map_err(|_| LupaError::InvalidRepo("no es un repo git".to_string()))?;
        Ok(provider)
    }

    fn run_bytes(&self, args: &[&str]) -> Result<Vec<u8>> {
        let output = Command::new(&self.binary)
            .arg("-C")
            .arg(&self.repo)
            .args([
                "--no-pager",
                "-c",
                "color.ui=false",
                "-c",
                "core.quotepath=false",
            ])
            .args(args)
            .output()
            .map_err(|_| LupaError::GitUnavailable("no se pudo ejecutar git".to_string()))?;
        if !output.status.success() {
            // No se propaga stderr: puede contener rutas o contenido del repo.
            let code = output.status.code().unwrap_or(-1);
            return Err(LupaError::GitFailed(format!("git fallo (codigo {code})")));
        }
        Ok(output.stdout)
    }

    fn run(&self, args: &[&str]) -> Result<String> {
        Ok(String::from_utf8(self.run_bytes(args)?)?.trim().to_string())
    }

    pub fn head_full(&self) -> Result<String> {
        let head = self.run(&["rev-parse", "HEAD"])?;
        if head.len() != 40 || !head.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(LupaError::InvalidRepo(
                "HEAD no es un hash valido".to_string(),
            ));
        }
        Ok(head)
    }

    pub fn facts(&self) -> Result<GitFacts> {
        let head_full = self.head_full()?;
        let branch = self.run(&["rev-parse", "--abbrev-ref", "HEAD"])?;
        let subject = self.run(&["log", "-1", "--format=%s"])?;
        let count = self.run(&["rev-list", "--count", "HEAD"])?;
        let commit_count = count.parse::<u32>().map_err(|_| {
            LupaError::GitFailed("rev-list devolvio un numero invalido".to_string())
        })?;
        let status = self.run_bytes(&["status", "--porcelain=v1", "-z"])?;
        Ok(GitFacts {
            branch: redact(&branch),
            head: head_full.chars().take(7).collect(),
            head_full,
            last_commit_subject: redact(&subject),
            commit_count,
            dirty: !status.is_empty(),
        })
    }

    pub fn validate_ref(&self, reference: &str) -> Result<()> {
        let allowed = reference.starts_with(|c: char| c.is_ascii_alphanumeric())
            && reference.chars().all(|c| {
                c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '/' | '^' | '~' | '-')
            });
        if !allowed {
            return Err(LupaError::InvalidRepo(
                "ref invalida: formato no permitido".to_string(),
            ));
        }
        self.run(&["check-ref-format", "--branch", reference])
            .map_err(|_| LupaError::InvalidRepo("ref invalida: git la rechazo".to_string()))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn git_binary_rejects_relative_traversal() {
        std::env::set_var("LUPA_GIT_BIN", "../git");
        assert!(resolve_binary().is_err());
        std::env::remove_var("LUPA_GIT_BIN");
    }
}
