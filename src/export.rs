use crate::checks::{CheckFinding, CheckKind};
use crate::domain::CommitInfo;
use crate::redaction::redact;

/// Datos ya calculados que alimentan el resumen. No se lee nada del disco aqui:
/// el render es puro y determinista para el mismo contenido.
pub struct PrSummary<'a> {
    pub from: &'a str,
    pub to: &'a str,
    pub commits: &'a [CommitInfo],
    pub files: &'a [String],
    pub findings: &'a [CheckFinding],
}

/// Genera un resumen de PR en Markdown con secciones fijas. Todo texto pasa por
/// `redact`; los emails del commit no se publican.
pub fn render(summary: &PrSummary<'_>) -> String {
    let mut out = String::from("# Resumen de PR\n\n");

    out.push_str("## Resumen\n");
    out.push_str(&format!(
        "Rango `{}..{}` con {} commit(s) y {} archivo(s).\n",
        redact(summary.from),
        redact(summary.to),
        summary.commits.len(),
        summary.files.len()
    ));
    out.push('\n');

    out.push_str("## Commits\n");
    if summary.commits.is_empty() {
        out.push_str("Sin commits en el rango.\n");
    } else {
        for commit in summary.commits {
            out.push_str(&format!(
                "- `{}` {}\n",
                redact(&commit.short_hash),
                redact(&commit.subject)
            ));
        }
    }
    out.push('\n');

    out.push_str("## Archivos\n");
    if summary.files.is_empty() {
        out.push_str("Sin archivos cambiados.\n");
    } else {
        for file in summary.files {
            out.push_str(&format!("- {}\n", redact(file)));
        }
    }
    out.push('\n');

    out.push_str("## Hallazgos\n");
    if summary.findings.is_empty() {
        out.push_str("Sin hallazgos deterministas.\n");
    } else {
        for finding in summary.findings {
            out.push_str(&format!(
                "- [ ] {} ({})\n",
                redact(&finding.message),
                kind_label(finding.kind)
            ));
        }
    }
    out.push('\n');

    out.push_str("## Plan de pruebas\n");
    out.push_str("- [ ] `cargo fmt --all --check`\n");
    out.push_str("- [ ] `cargo clippy --all-targets -- -D warnings`\n");
    out.push_str("- [ ] `cargo test --all-targets`\n");
    out
}

fn kind_label(kind: CheckKind) -> &'static str {
    match kind {
        CheckKind::Secret => "secreto",
        CheckKind::Todo => "marcador",
        CheckKind::LargeFile => "archivo grande",
        CheckKind::MissingLockfile => "lockfile faltante",
    }
}
