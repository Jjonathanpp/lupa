use crate::domain::GitFacts;
use crate::errors::{LupaError, Result};
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct GitProvider {
    repo: PathBuf,
    binary: String,
}

impl GitProvider {
    pub fn new(repo: &Path) -> Result<Self> {
        if !repo.is_dir() || !repo.join(".git").exists() {
            return Err(LupaError::InvalidRepo(format!(
                "{} no es un repo git",
                repo.display()
            )));
        }
        let binary = std::env::var("LUPA_GIT_BIN").unwrap_or_else(|_| "git".to_string());
        let version = Command::new(&binary)
            .arg("--version")
            .output()
            .map_err(|error| LupaError::GitUnavailable(error.to_string()))?;
        if !version.status.success() {
            return Err(LupaError::GitUnavailable("git --version falló".to_string()));
        }
        Ok(Self {
            repo: repo.to_path_buf(),
            binary,
        })
    }

    fn run(&self, args: &[&str]) -> Result<String> {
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
            .map_err(|error| LupaError::GitUnavailable(error.to_string()))?;
        if !output.status.success() {
            return Err(LupaError::GitFailed(
                String::from_utf8_lossy(&output.stderr).trim().to_string(),
            ));
        }
        Ok(String::from_utf8(output.stdout)?.trim().to_string())
    }

    pub fn head_full(&self) -> Result<String> {
        let head = self.run(&["rev-parse", "HEAD"])?;
        if head.len() != 40 || !head.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(LupaError::InvalidRepo("HEAD no es un hash válido".to_string()));
        }
        Ok(head)
    }

    pub fn facts(&self) -> Result<GitFacts> {
        let head_full = self.head_full()?;
        let branch = self.run(&["rev-parse", "--abbrev-ref", "HEAD"])?;
        let subject = self.run(&["log", "-1", "--format=%s"])?;
        let count = self.run(&["rev-list", "--count", "HEAD"])?;
        let commit_count = count
            .parse::<u32>()
            .map_err(|_| LupaError::GitFailed("rev-list devolvió un número inválido".to_string()))?;
        let status = Command::new(&self.binary)
            .arg("-C")
            .arg(&self.repo)
            .args(["status", "--porcelain=v1", "-z"])
            .output()
            .map_err(|error| LupaError::GitUnavailable(error.to_string()))?;
        Ok(GitFacts {
            branch,
            head: head_full.chars().take(7).collect(),
            head_full,
            last_commit_subject: subject,
            commit_count,
            dirty: !status.stdout.is_empty(),
        })
    }

    pub fn validate_ref(&self, reference: &str) -> Result<()> {
        let allowed = reference.starts_with(|c: char| c.is_ascii_alphanumeric())
            && reference.chars().all(|c| {
                c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '/' | '^' | '~' | '-')
            });
        if !allowed {
            return Err(LupaError::InvalidRepo(format!("ref inválida: {reference}")));
        }
        let output = Command::new(&self.binary)
            .arg("-C")
            .arg(&self.repo)
            .args(["check-ref-format", "--branch", reference])
            .output()
            .map_err(|error| LupaError::GitUnavailable(error.to_string()))?;
        if output.status.success() {
            Ok(())
        } else {
            Err(LupaError::InvalidRepo(format!("ref inválida: {reference}")))
        }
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
