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

    // ANSI color codes matching the web palette
    const RESET: &str = "\u{1b}[0m";
    const BOLD: &str = "\u{1b}[1m";
    const DIM: &str = "\u{1b}[2m";
    const ACCENT: &str = "\u{1b}[38;2;34;197;94m"; // #22C55E
    const INFO: &str = "\u{1b}[38;2;56;189;248m"; // #38BDF8
    const WARN: &str = "\u{1b}[38;2;245;158;11m"; // #F59E0B
    const DANGER: &str = "\u{1b}[38;2;248;113;113m"; // #F87171
    const MUTED: &str = "\u{1b}[38;2;148;163;184m"; // #94A3B8
    const TEXT: &str = "\u{1b}[38;2;248;250;252m"; // #F8FAFC
    const TEXT2: &str = "\u{1b}[38;2;226;232;240m"; // #E2E8F0

    let paint = |code: &str, text: &str| {
        if color {
            format!("{code}{text}{RESET}")
        } else {
            text.to_string()
        }
    };
    let title = |text: &str| paint(&format!("{BOLD}{ACCENT}"), text);
    let subtitle = |text: &str| paint(&format!("{BOLD}{INFO}"), text);
    let dim = |text: &str| paint(DIM, text);
    let accent = |text: &str| paint(ACCENT, text);
    let info = |text: &str| paint(INFO, text);
    let warn = |text: &str| paint(WARN, text);
    let _danger = |text: &str| paint(DANGER, text);
    let _muted = |text: &str| paint(MUTED, text);
    let text_color = |text: &str| paint(TEXT, text);
    let text2 = |text: &str| paint(TEXT2, text);

    let cites = |refs: &[EvidenceRef]| -> String {
        refs.iter()
            .map(|reference| dim(&redact(&render(reference))))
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

    // Header with accent line
    let header_line = "═".repeat(60);
    out.push_str(&format!(
        "{}\n{}\n",
        title(&format!("▓▓▓ RADAR — {}", redact(name))),
        dim(&header_line)
    ));

    let state_label = if git.dirty {
        warn("● con cambios sin confirmar")
    } else {
        accent("● limpio")
    };
    out.push_str(&format!(
        "  rama {} · HEAD {} · {} commits · {}\n",
        info(&redact(&git.branch)),
        info(&redact(&git.head)),
        text_color(&git.commit_count.to_string()),
        state_label
    ));
    out.push_str(&format!(
        "  huella {} · generado {}\n\n",
        dim(&card.fingerprint[..12]),
        dim(&card.generated_at)
    ));

    let section = |out: &mut String, heading: &str, rows: &[(&str, &Claim)]| {
        if rows.is_empty() {
            return;
        }
        out.push_str(&format!("\n{}\n", subtitle(heading)));
        let sep = "─".repeat(40);
        out.push_str(&dim(&sep));
        out.push('\n');
        let width = rows
            .iter()
            .map(|(label, _)| label.chars().count())
            .max()
            .unwrap_or(0);
        for (label, claim) in rows {
            let pad = width - label.chars().count();
            out.push_str(&format!(
                "  {}{}  {}\n    {}\n",
                dim(label),
                " ".repeat(pad),
                text2(&redact(&claim.text)),
                dim(&cites(&claim.evidence))
            ));
        }
    };

    let mut stack: Vec<(&str, &Claim)> = facts.languages.iter().map(|c| ("lenguaje", c)).collect();
    if let Some(license) = &facts.license {
        stack.push(("licencia", license));
    }
    section(&mut out, "STACK", &stack);

    let start: Vec<(&str, &Claim)> = facts
        .start_commands
        .iter()
        .map(|c| ("comando", c))
        .chain(facts.entry_points.iter().map(|c| ("entrada", c)))
        .collect();
    section(&mut out, "ARRANQUE", &start);

    let detected = |claims: &[Claim]| -> String {
        if claims.is_empty() {
            dim("no detectado").to_string()
        } else {
            claims
                .iter()
                .map(|c| text2(&redact(&c.text)))
                .collect::<Vec<_>>()
                .join(", ")
        }
    };
    out.push_str(&format!("\n{}\n", subtitle("CALIDAD")));
    let sep2 = "─".repeat(40);
    out.push_str(&dim(&sep2));
    out.push('\n');
    out.push_str(&format!("  tests: {}\n", detected(&facts.tests_detected)));
    out.push_str(&format!("  ci: {}\n", detected(&facts.ci_detected)));

    out.push_str(&format!(
        "\n{}\n",
        subtitle(&format!("RIESGOS ({})", facts.risks.len()))
    ));
    let sep3 = "─".repeat(40);
    out.push_str(&dim(&sep3));
    out.push('\n');
    if facts.risks.is_empty() {
        out.push_str(&format!("  {}\n", dim("sin riesgos detectados")));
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
        let is_warn = group
            .iter()
            .any(|r| r.severity == crate::domain::Severity::Warn);
        let kind_label = if is_warn {
            warn(kind.label())
        } else {
            info(kind.label())
        };
        out.push_str(&format!("  {} ×{}\n", kind_label, group.len()));
        for risk in group.iter().take(VISIBLE_RISKS) {
            out.push_str(&format!(
                "    ▸ {}  {}\n",
                text2(&redact(&risk.message)),
                dim(&cites(&risk.evidence))
            ));
        }
        if group.len() > VISIBLE_RISKS {
            out.push_str(&format!(
                "    {} {} más\n",
                dim("…"),
                dim(&format!("{}", group.len() - VISIBLE_RISKS))
            ));
        }
    }

    // Footer
    let footer_line = "═".repeat(60);
    out.push_str(&format!("\n{}\n", dim(&footer_line)));
    out.push_str(&dim("  ficha determinista · sin IA · solo tu equipo\n"));
    out
}
