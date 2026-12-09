use crate::domain::RadarCard;
use crate::errors::{LupaError, Result};
use crate::facts::FactExtractor;
use crate::fingerprint::compute_fingerprint;
use crate::git::GitProvider;
use crate::repo::repo_id;
use std::path::Path;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

pub fn build_card(repo: &Path, git: &GitProvider) -> Result<RadarCard> {
    let git_facts = git.facts()?;
    let head_full = git_facts.head_full.clone();
    let dirty = git_facts.dirty;
    let facts = FactExtractor::new(repo).extract(&git_facts)?;
    let fingerprint = compute_fingerprint(repo, &facts, &head_full, dirty)?;
    let generated_at = OffsetDateTime::now_utc()
        .format(&Rfc3339)
        .map_err(|error| LupaError::InvalidConfig(error.to_string()))?;
    Ok(RadarCard {
        repo_id: repo_id(repo)?,
        fingerprint,
        generated_at,
        from_cache: false,
        facts,
    })
}

/// Riesgos visibles por grupo en la terminal antes de resumir el resto.
const VISIBLE_RISKS: usize = 5;

/// Ficha en texto para la terminal: resumen, secciones y citas. Todo texto
/// pasa por `redact`. Con `color` usa escapes ANSI; sin él, texto plano.
pub fn render_text(card: &RadarCard, color: bool) -> String {
    use crate::domain::{Claim, EvidenceRef, RiskKind};
    use crate::evidence::render;
    use crate::redaction::redact;

    let paint = |code: &str, text: &str| {
        if color {
            format!("\u{1b}[{code}m{text}\u{1b}[0m")
        } else {
            text.to_string()
        }
    };
    let title = |text: &str| paint("1;32", text);
    let dim = |text: &str| paint("2", text);
    let cites = |refs: &[EvidenceRef]| -> String {
        refs.iter()
            .map(|reference| redact(&render(reference)))
            .collect::<Vec<_>>()
            .join(", ")
    };

    let facts = &card.facts;
    let git = &facts.git;
    let name = card
        .repo_id
        .trim_end_matches(['/', '\\'])
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(&card.repo_id);
    let mut out = String::new();
    out.push_str(&format!(
        "{}\n",
        title(&format!("RADAR — {}", redact(name)))
    ));
    let state = if git.dirty {
        paint("33", "con cambios sin confirmar")
    } else {
        paint("32", "limpio")
    };
    out.push_str(&format!(
        "rama {} · HEAD {} · {} commits · {state}\n",
        redact(&git.branch),
        redact(&git.head),
        git.commit_count
    ));

    let section = |out: &mut String, heading: &str, rows: &[(&str, &Claim)]| {
        if rows.is_empty() {
            return;
        }
        out.push_str(&format!("\n{}\n", title(heading)));
        let width = rows
            .iter()
            .map(|(label, _)| label.chars().count())
            .max()
            .unwrap_or(0);
        for (label, claim) in rows {
            let pad = width - label.chars().count();
            out.push_str(&format!(
                "  {}{}  {}  {}\n",
                dim(label),
                " ".repeat(pad),
                redact(&claim.text),
                dim(&cites(&claim.evidence))
            ));
        }
    };

    let mut stack: Vec<(&str, &Claim)> = facts.languages.iter().map(|c| ("lenguaje", c)).collect();
    if let Some(license) = &facts.license {
        stack.push(("licencia", license));
    }
    section(&mut out, "Stack", &stack);

    let start: Vec<(&str, &Claim)> = facts
        .start_commands
        .iter()
        .map(|c| ("comando", c))
        .chain(facts.entry_points.iter().map(|c| ("entrada", c)))
        .collect();
    section(&mut out, "Arranque", &start);

    let detected = |claims: &[Claim]| {
        if claims.is_empty() {
            "no detectado".to_string()
        } else {
            claims
                .iter()
                .map(|c| redact(&c.text))
                .collect::<Vec<_>>()
                .join(", ")
        }
    };
    out.push_str(&format!("\n{}\n", title("Calidad")));
    out.push_str(&format!("  tests: {}\n", detected(&facts.tests_detected)));
    out.push_str(&format!("  ci: {}\n", detected(&facts.ci_detected)));

    out.push_str(&format!(
        "\n{}\n",
        title(&format!("Riesgos ({})", facts.risks.len()))
    ));
    if facts.risks.is_empty() {
        out.push_str("  sin riesgos detectados\n");
    }
    for kind in RiskKind::ORDER {
        let group: Vec<_> = facts
            .risks
            .iter()
            .filter(|risk| risk.kind == kind)
            .collect();
        if group.is_empty() {
            continue;
        }
        out.push_str(&format!(
            "  {} ×{}\n",
            paint("33", kind.label()),
            group.len()
        ));
        for risk in group.iter().take(VISIBLE_RISKS) {
            out.push_str(&format!(
                "    {}  {}\n",
                redact(&risk.message),
                dim(&cites(&risk.evidence))
            ));
        }
        if group.len() > VISIBLE_RISKS {
            out.push_str(&format!(
                "    {}\n",
                dim(&format!("… y {} más", group.len() - VISIBLE_RISKS))
            ));
        }
    }
    out
}
