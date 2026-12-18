use crate::domain::{CommitInfo, DiffFile, DiffLine, GitFacts, UnifiedDiff};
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
        self.validate_ref_for(reference, None)
    }

    /// Valida una ref y, si se conoce el parámetro (--from/--to), lo nombra en
    /// el error. Nunca repite el valor recibido.
    fn validate_ref_for(&self, reference: &str, label: Option<&str>) -> Result<()> {
        let subject = match label {
            Some(label) => format!("ref invalida para --{label}"),
            None => "ref invalida".to_string(),
        };
        let allowed = reference.starts_with(|c: char| c.is_ascii_alphanumeric())
            && reference.chars().all(|c| {
                c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '/' | '^' | '~' | '-')
            });
        if !allowed {
            return Err(LupaError::InvalidRepo(format!(
                "{subject}: formato no permitido"
            )));
        }
        // Acepta HEAD/ramas/SHAs válidos; rechaza lo que no resuelve a commit.
        // El formato ya fue validado para evitar opciones/inyectables.
        let target = format!("{reference}^{{commit}}");
        self.run(&["rev-parse", "--verify", "--quiet", &target])
            .map_err(|_| {
                LupaError::InvalidRepo(format!(
                    "{subject}: git la rechazo; revisa el nombre con git branch -a o usa HEAD~N"
                ))
            })?;
        Ok(())
    }

    /// Compara dos refs validadas y lista archivos cambiados (por ruta).
    pub fn compare_refs(&self, from: &str, to: &str) -> Result<Vec<String>> {
        self.validate_ref_for(from, Some("from"))?;
        self.validate_ref_for(to, Some("to"))?;
        let range = format!("{from}..{to}");
        let out = self.run_bytes(&["diff", "--name-only", &range])?;
        let text = String::from_utf8(out)?;
        let mut files = Vec::new();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            files.push(redact(line));
        }
        files.sort();
        files.dedup();
        Ok(files)
    }

    /// Diff unificado estable entre refs validadas, con números de línea.
    pub fn diff_unified(&self, from: &str, to: &str) -> Result<UnifiedDiff> {
        self.validate_ref_for(from, Some("from"))?;
        self.validate_ref_for(to, Some("to"))?;
        let range = format!("{from}..{to}");
        let out = self.run_bytes(&["diff", "--unified=3", "--no-color", &range])?;
        let text = String::from_utf8(out)?;
        parse_unified_diff(&text)
    }

    /// Lista commits en orden cronológico inverso (más reciente primero).
    /// Formato fijo con separador de registro para evitar ambigüedad.
    pub fn list_commits(&self) -> Result<Vec<CommitInfo>> {
        // %H hash, %h short, %an name, %ae email, %aI iso date, %s subject; %x1e record sep
        let arg = commit_format_arg();
        let out = self.run_bytes(&["log", "--date=iso-strict", &arg])?;
        parse_commits(&out)
    }

    /// Lista solo los commits del rango `from..to`, en orden cronológico
    /// inverso. Valida las dos refs antes de ejecutar git.
    pub fn commits_between(&self, from: &str, to: &str) -> Result<Vec<CommitInfo>> {
        self.validate_ref_for(from, Some("from"))?;
        self.validate_ref_for(to, Some("to"))?;
        let arg = commit_format_arg();
        let range = format!("{from}..{to}");
        let out = self.run_bytes(&["log", "--date=iso-strict", &arg, &range])?;
        parse_commits(&out)
    }
}

fn commit_format_arg() -> String {
    let format = "%H%x1f%h%x1f%an%x1f%ae%x1f%aI%x1f%s%x1e";
    format!("--format={format}")
}

fn parse_commits(out: &[u8]) -> Result<Vec<CommitInfo>> {
    let text = String::from_utf8(out.to_vec())?;
    let mut commits = Vec::new();
    for record in text.split('\x1e') {
        let record = record.trim_matches(|c| c == '\n' || c == '\r');
        if record.is_empty() {
            continue;
        }
        let parts: Vec<&str> = record.splitn(6, '\x1f').collect();
        if parts.len() != 6 {
            return Err(LupaError::GitFailed(
                "formato de commit inesperado".to_string(),
            ));
        }
        commits.push(CommitInfo {
            hash: parts[0].to_string(),
            short_hash: parts[1].to_string(),
            author_name: redact(parts[2]),
            author_email: redact(parts[3]),
            date: parts[4].to_string(),
            subject: redact(parts[5]),
        });
    }
    Ok(commits)
}

fn parse_unified_diff(text: &str) -> Result<UnifiedDiff> {
    let mut files: Vec<DiffFile> = Vec::new();
    let mut current: Option<DiffFile> = None;
    let mut old_line: usize = 0;
    let mut new_line: usize = 0;

    let mut in_hunk = false;

    for line in text.lines() {
        // Fuera de un hunk solo hay cabeceras. Dentro, una linea agregada
        // puede empezar con '+' y parecerse a una cabecera: no se descarta.
        if line.starts_with("diff --git ") {
            if let Some(file) = current.take() {
                files.push(file);
            }
            in_hunk = false;
            continue;
        }
        if !in_hunk {
            if let Some(path) = line.strip_prefix("+++ b/") {
                if let Some(file) = current.take() {
                    files.push(file);
                }
                current = Some(DiffFile {
                    path: redact(path),
                    lines: Vec::new(),
                });
                continue;
            }
            if line.starts_with("--- ") || is_file_metadata(line) {
                continue;
            }
        }
        if let Some(h) = line.strip_prefix("@@ ") {
            in_hunk = true;
            // @@ -l,s +l,s @@
            if let Some((old_s, new_s)) = parse_hunk_header(h) {
                old_line = old_s;
                new_line = new_s;
            }
            if let Some(file) = current.as_mut() {
                file.lines.push(DiffLine {
                    text: line.to_string(),
                    old_line: None,
                    new_line: None,
                });
            }
            continue;
        }
        let Some(file) = current.as_mut() else {
            continue;
        };
        if let Some(rest) = line.strip_prefix('+') {
            file.lines.push(DiffLine {
                text: format!("+{rest}"),
                old_line: None,
                new_line: Some(new_line),
            });
            new_line += 1;
        } else if let Some(rest) = line.strip_prefix('-') {
            file.lines.push(DiffLine {
                text: format!("-{rest}"),
                old_line: Some(old_line),
                new_line: None,
            });
            old_line += 1;
        } else if let Some(rest) = line.strip_prefix(' ') {
            file.lines.push(DiffLine {
                text: format!(" {rest}"),
                old_line: Some(old_line),
                new_line: Some(new_line),
            });
            old_line += 1;
            new_line += 1;
        } else if line == r"\ No newline at end of file" {
            file.lines.push(DiffLine {
                text: line.to_string(),
                old_line: None,
                new_line: None,
            });
        }
    }
    if let Some(file) = current.take() {
        files.push(file);
    }
    Ok(UnifiedDiff { files })
}

/// Cabeceras de archivo que no son contenido del diff. Solo se consultan fuera
/// de un hunk, para no confundir una linea agregada que empiece como cabecera.
fn is_file_metadata(line: &str) -> bool {
    const PREFIXES: &[&str] = &[
        "index ",
        "new file mode ",
        "deleted file mode ",
        "old mode ",
        "new mode ",
        "similarity index ",
        "dissimilarity index ",
        "rename from ",
        "rename to ",
        "copy from ",
        "copy to ",
        "Binary files ",
    ];
    PREFIXES.iter().any(|prefix| line.starts_with(prefix))
}
fn parse_hunk_header(h: &str) -> Option<(usize, usize)> {
    // "-1,3 +1,4 @@" or "-1 +1 @@"
    let mut parts = h.split_whitespace();
    let old = parts.next()?; // -1,3
    let new = parts.next()?; // +1,4
    let old_n = old
        .trim_start_matches('-')
        .split(',')
        .next()?
        .parse()
        .ok()?;
    let new_n = new
        .trim_start_matches('+')
        .split(',')
        .next()?
        .parse()
        .ok()?;
    Some((old_n, new_n))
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
