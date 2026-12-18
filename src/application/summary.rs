use crate::checks;
use crate::errors::Result;
use crate::export::{render, PrSummary};
use crate::git::GitProvider;
use std::path::Path;

/// Resultado ya renderizado del resumen de PR y sus conteos para el historial.
pub struct BuiltSummary {
    pub markdown: String,
    pub commits: usize,
    pub files: usize,
    pub findings: usize,
}

/// Construye el resumen determinista a partir de git y los chequeos fijos.
/// Las refs se validan antes de ejecutar cualquier comando con ellas.
pub fn build(repo: &Path, git: &GitProvider, from: &str, to: &str) -> Result<BuiltSummary> {
    git.validate_ref(from)?;
    git.validate_ref(to)?;
    let commits = git.commits_between(from, to)?;
    let files = git.compare_refs(from, to)?;
    let diff = git.diff_unified(from, to)?;
    let findings = checks::check_diff(repo, &diff)?;
    let markdown = render(&PrSummary {
        from,
        to,
        commits: &commits,
        files: &files,
        findings: &findings,
    });
    Ok(BuiltSummary {
        markdown,
        commits: commits.len(),
        files: files.len(),
        findings: findings.len(),
    })
}

/// Detalle estable que se guarda en el ledger para una exportación.
pub fn ledger_detail(from: &str, to: &str, summary: &BuiltSummary) -> String {
    format!(
        "resumen PR {from}..{to}: {} commit(s), {} archivo(s), {} hallazgo(s)",
        summary.commits, summary.files, summary.findings
    )
}
