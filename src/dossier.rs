use crate::domain::{Claim, EvidenceRef, FolderNode, GitFacts, ManifestInfo, RadarCard, RiskFacts};
use crate::evidence::render;
use crate::redaction::redact;
use std::path::{Component, Path};

/// Dossier compacto y seguro para enviar al modelo local.
/// Es dato, no instrucción: no interpreta nada del repo como orden.
pub fn build(card: &RadarCard, max_chars: usize) -> String {
    let mut out = String::new();
    for line in lines(card) {
        if !push_line(&mut out, &line, max_chars) {
            break;
        }
    }
    out
}

fn lines(card: &RadarCard) -> Vec<String> {
    let mut result = Vec::new();
    push_claims(&mut result, "lenguaje", &card.facts.languages);
    push_claims(&mut result, "entrada", &card.facts.entry_points);
    push_claims(&mut result, "arranque", &card.facts.start_commands);
    push_claims(&mut result, "tests", &card.facts.tests_detected);
    push_claims(&mut result, "ci", &card.facts.ci_detected);
    push_claims(&mut result, "archivo clave", &card.facts.key_files);
    push_license(&mut result, card.facts.license.as_ref());
    push_manifests(&mut result, &card.facts.manifests);
    push_risks(&mut result, &card.facts.risks);
    push_folders(&mut result, &card.facts.folder_map);
    push_git(&mut result, &card.facts.git);
    result
}

fn push_claims(out: &mut Vec<String>, label: &str, claims: &[Claim]) {
    for claim in claims {
        push_claim(out, label, claim);
    }
}

fn push_claim(out: &mut Vec<String>, label: &str, claim: &Claim) {
    out.push(format_line(label, &claim.text, &claim.evidence));
}

fn push_license(out: &mut Vec<String>, license: Option<&Claim>) {
    if let Some(claim) = license {
        push_claim(out, "licencia", claim);
    }
}

fn push_manifests(out: &mut Vec<String>, manifests: &[ManifestInfo]) {
    for item in manifests {
        let reference = EvidenceRef {
            path: item.path.clone(),
            line: Some(item.line),
        };
        out.push(format_line("manifiesto", &item.kind, &[reference]));
    }
}

fn push_risks(out: &mut Vec<String>, risks: &[RiskFacts]) {
    for risk in risks {
        out.push(format_line("riesgo", &risk.message, &risk.evidence));
    }
}

fn push_folders(out: &mut Vec<String>, folders: &[FolderNode]) {
    for node in folders {
        let text = format!("{}: {}", node.path, node.note);
        out.push(format_line("carpeta", &text, &[]));
    }
}

fn push_git(out: &mut Vec<String>, git: &GitFacts) {
    let branch = redact(&git.branch);
    let subject = redact(&git.last_commit_subject);
    out.push(format!("git: rama {branch}; último commit {subject}"));
}

fn format_line(label: &str, text: &str, evidence: &[EvidenceRef]) -> String {
    let safe = redact(text);
    let cites: Vec<String> = evidence
        .iter()
        .filter(|reference| is_citable(reference))
        .map(|reference| redact(&render(reference)))
        .collect();
    if cites.is_empty() {
        format!("{label}: {safe}")
    } else {
        format!("{label}: {safe} [{}]", cites.join(", "))
    }
}

/// Comprobación sintáctica: `build` no tiene el repo a mano, así que solo
/// publica citas con línea y ruta relativa sin traversal. La verificación
/// completa contra el disco sigue en `evidence::is_valid_evidence`.
fn is_citable(reference: &EvidenceRef) -> bool {
    let Some(line) = reference.line else {
        return false;
    };
    if line == 0 {
        return false;
    }
    let path = Path::new(&reference.path);
    if path.as_os_str().is_empty() || path.is_absolute() {
        return false;
    }
    !path.components().any(|part| {
        matches!(
            part,
            Component::ParentDir | Component::RootDir | Component::Prefix(_) | Component::CurDir
        )
    })
}

/// Añade una línea completa o el prefijo que cabe. Corta por caracteres, nunca
/// por bytes, para no partir un carácter UTF-8.
fn push_line(out: &mut String, line: &str, max_chars: usize) -> bool {
    let remaining = max_chars.saturating_sub(out.chars().count());
    if remaining == 0 {
        return false;
    }
    let with_newline = format!("{line}\n");
    if with_newline.chars().count() <= remaining {
        out.push_str(&with_newline);
        return true;
    }
    let prefix: String = line.chars().take(remaining).collect();
    out.push_str(&prefix);
    false
}
