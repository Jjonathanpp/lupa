use crate::domain::{
    Claim, EvidenceRef, FolderNode, GitFacts, ManifestInfo, RadarCard, RiskFacts, RiskKind,
    Severity,
};
use crate::evidence::render as render_evidence;
use crate::web::escape::escape_html;
use crate::web::layout::{document_end, document_start, nav, repo_name};

/// Riesgos visibles por grupo antes de plegar el resto en `<details>`.
const VISIBLE_RISKS: usize = 8;

pub fn render_card(card: &RadarCard) -> String {
    let facts = &card.facts;
    let mut out = document_start("Radar — lupa");
    out.push_str(&nav("radar"));
    out.push_str(&format!(
        "<main data-page=\"radar\" data-cache=\"{}\" data-fingerprint=\"{}\">\n",
        cache_state(card.from_cache),
        escape_html(&card.fingerprint)
    ));

    render_header(&mut out, card);
    render_stats(&mut out, card);

    out.push_str("<div class=\"grid\">\n");
    render_git(&mut out, &facts.git);
    render_stack(&mut out, card);
    render_start(&mut out, &facts.entry_points, &facts.start_commands);
    render_detected(&mut out, "Pruebas", &facts.tests_detected);
    render_detected(&mut out, "CI", &facts.ci_detected);
    render_key_files(&mut out, &facts.key_files);
    render_risks(&mut out, &facts.risks);
    render_folder(&mut out, &facts.folder_map);
    out.push_str("</div>\n");

    out.push_str(&document_end(
        "Ficha determinista · sin IA · servida solo en tu equipo",
    ));
    out
}

fn cache_state(from_cache: bool) -> &'static str {
    if from_cache {
        "hit"
    } else {
        "miss"
    }
}

fn render_header(out: &mut String, card: &RadarCard) {
    let git = &card.facts.git;
    let short: String = card.fingerprint.chars().take(12).collect();
    out.push_str("<header class=\"top\">\n");
    out.push_str(&format!(
        "<h1>Radar <span class=\"repo-name\">{}</span></h1>\n",
        escape_html(repo_name(&card.repo_id))
    ));
    out.push_str(&format!(
        "<p class=\"meta\">{} · generado {} · huella {}</p>\n",
        escape_html(&card.repo_id),
        escape_html(&card.generated_at),
        escape_html(&short)
    ));
    let (state_class, state_text) = if git.dirty {
        ("warn", "con cambios sin confirmar")
    } else {
        ("ok", "limpio")
    };
    out.push_str(&format!(
        "<div class=\"badges\"><span class=\"badge\">rama {}</span><span class=\"badge\">HEAD {}</span><span class=\"badge {state_class}\">{state_text}</span><span class=\"badge\">caché {}</span></div>\n",
        escape_html(&git.branch),
        escape_html(&git.head),
        cache_state(card.from_cache)
    ));
    out.push_str("</header>\n");
}

fn render_stats(out: &mut String, card: &RadarCard) {
    let facts = &card.facts;
    let yes_no = |items: &[Claim]| if items.is_empty() { "no" } else { "sí" };
    let risks = facts.risks.len();
    out.push_str("<div class=\"stats\">\n");
    push_stat(out, &facts.languages.len().to_string(), "lenguajes", false);
    push_stat(out, &facts.git.commit_count.to_string(), "commits", false);
    push_stat(out, &risks.to_string(), "riesgos", risks > 0);
    push_stat(out, yes_no(&facts.tests_detected), "tests", false);
    push_stat(out, yes_no(&facts.ci_detected), "ci", false);
    out.push_str("</div>\n");
}

fn push_stat(out: &mut String, value: &str, label: &str, alert: bool) {
    let class = if alert { "stat alert" } else { "stat" };
    out.push_str(&format!(
        "<div class=\"{class}\"><span class=\"stat-value\">{}</span><span class=\"stat-label\">{}</span></div>\n",
        escape_html(value),
        escape_html(label)
    ));
}

fn render_git(out: &mut String, git: &GitFacts) {
    out.push_str("<section><h2>Git</h2><dl>\n");
    let count = git.commit_count.to_string();
    let rows = [
        ("rama", git.branch.as_str()),
        ("HEAD", git.head.as_str()),
        ("último commit", git.last_commit_subject.as_str()),
        ("commits", count.as_str()),
        ("cambios sin confirmar", if git.dirty { "sí" } else { "no" }),
    ];
    for (label, value) in rows {
        out.push_str(&format!(
            "<dt>{}</dt><dd>{}</dd>\n",
            escape_html(label),
            escape_html(value)
        ));
    }
    out.push_str("</dl></section>\n");
}

fn render_stack(out: &mut String, card: &RadarCard) {
    let facts = &card.facts;
    out.push_str("<section><h2>Stack</h2>\n<h3>Lenguajes</h3>\n");
    push_claims_or_empty(out, &facts.languages, false);
    out.push_str("<h3>Licencia</h3>\n");
    match &facts.license {
        Some(license) => push_claims_or_empty(out, std::slice::from_ref(license), false),
        None => out.push_str("<p class=\"empty\">no detectado</p>\n"),
    }
    out.push_str("<h3>Manifiestos</h3>\n");
    render_manifests(out, &facts.manifests);
    out.push_str("</section>\n");
}

fn render_start(out: &mut String, entries: &[Claim], commands: &[Claim]) {
    out.push_str("<section><h2>Arranque</h2>\n<h3>Comandos</h3>\n");
    push_claims_or_empty(out, commands, true);
    out.push_str("<h3>Puntos de entrada</h3>\n");
    push_claims_or_empty(out, entries, true);
    out.push_str("</section>\n");
}

fn render_detected(out: &mut String, title: &str, claims: &[Claim]) {
    out.push_str(&format!("<section><h2>{}</h2>\n", escape_html(title)));
    push_claims_or_empty(out, claims, false);
    out.push_str("</section>\n");
}

fn render_key_files(out: &mut String, claims: &[Claim]) {
    if claims.is_empty() {
        return;
    }
    out.push_str("<section><h2>Archivos clave</h2>\n");
    push_claims_or_empty(out, claims, true);
    out.push_str("</section>\n");
}

/// Lista de afirmaciones con sus citas, o «no detectado» si no hay ninguna.
fn push_claims_or_empty(out: &mut String, claims: &[Claim], as_code: bool) {
    if claims.is_empty() {
        out.push_str("<p class=\"empty\">no detectado</p>\n");
        return;
    }
    out.push_str("<ul>\n");
    for claim in claims {
        let text = escape_html(&claim.text);
        if as_code {
            out.push_str(&format!("<li><code>{text}</code>"));
        } else {
            out.push_str(&format!("<li>{text}"));
        }
        push_evidence(out, &claim.evidence);
        out.push_str("</li>\n");
    }
    out.push_str("</ul>\n");
}

fn push_evidence(out: &mut String, references: &[EvidenceRef]) {
    for reference in references {
        out.push_str(&format!(
            "<span class=\"cite\">{}</span>",
            escape_html(&render_evidence(reference))
        ));
    }
}

fn render_manifests(out: &mut String, items: &[ManifestInfo]) {
    if items.is_empty() {
        out.push_str("<p class=\"empty\">no detectado</p>\n");
        return;
    }
    out.push_str("<ul>\n");
    for item in items {
        let reference = EvidenceRef {
            path: item.path.clone(),
            line: Some(item.line),
        };
        out.push_str(&format!("<li>{}", escape_html(&item.kind)));
        push_evidence(out, std::slice::from_ref(&reference));
        out.push_str("</li>\n");
    }
    out.push_str("</ul>\n");
}

fn severity_badge(severity: Severity) -> &'static str {
    match severity {
        Severity::Warn => "<span class=\"badge warn\">aviso</span>",
        Severity::Info => "<span class=\"badge info\">info</span>",
    }
}

fn render_risks(out: &mut String, risks: &[RiskFacts]) {
    out.push_str("<section class=\"wide\"><h2>Riesgos</h2>\n");
    if risks.is_empty() {
        out.push_str("<p class=\"empty\">sin riesgos detectados</p>\n</section>\n");
        return;
    }
    for kind in RiskKind::ORDER {
        let group: Vec<&RiskFacts> = risks.iter().filter(|risk| risk.kind == kind).collect();
        if group.is_empty() {
            continue;
        }
        let severity = if group.iter().any(|risk| risk.severity == Severity::Warn) {
            Severity::Warn
        } else {
            Severity::Info
        };
        out.push_str(&format!(
            "<div class=\"group\"><div class=\"group-head\"><strong>{}</strong><span class=\"count\">{}</span>{}</div>\n",
            escape_html(kind.label()),
            group.len(),
            severity_badge(severity)
        ));
        push_risk_list(out, &group[..group.len().min(VISIBLE_RISKS)]);
        if group.len() > VISIBLE_RISKS {
            let rest = &group[VISIBLE_RISKS..];
            out.push_str(&format!(
                "<details><summary>ver {} más</summary>\n",
                rest.len()
            ));
            push_risk_list(out, rest);
            out.push_str("</details>\n");
        }
        out.push_str("</div>\n");
    }
    out.push_str("</section>\n");
}

fn push_risk_list(out: &mut String, risks: &[&RiskFacts]) {
    out.push_str("<ul>\n");
    for risk in risks {
        out.push_str(&format!("<li>{}", escape_html(&risk.message)));
        push_evidence(out, &risk.evidence);
        out.push_str("</li>\n");
    }
    out.push_str("</ul>\n");
}

fn render_folder(out: &mut String, nodes: &[FolderNode]) {
    if nodes.is_empty() {
        return;
    }
    out.push_str("<section class=\"wide\"><h2>Mapa de carpetas</h2><ul class=\"chips\">\n");
    for node in nodes {
        let path = escape_html(&node.path);
        // La nota solo se muestra si dice algo más que la propia ruta.
        let note = node.note.trim_end_matches(['/', '\\']);
        if note.is_empty() || note == node.path {
            out.push_str(&format!("<li><code>{path}</code></li>\n"));
        } else {
            out.push_str(&format!(
                "<li><code>{path}</code> {}</li>\n",
                escape_html(&node.note)
            ));
        }
    }
    out.push_str("</ul></section>\n");
}

#[cfg(test)]
mod tests {
    use super::{cache_state, render_card};
    use crate::web::layout::repo_name;

    #[test]
    fn cache_state_has_exactly_two_values() {
        assert_eq!(cache_state(false), "miss");
        assert_eq!(cache_state(true), "hit");
    }

    #[test]
    fn repo_name_takes_last_segment_of_either_separator() {
        assert_eq!(repo_name("C:/code/demo"), "demo");
        assert_eq!(repo_name("C:\\code\\demo\\"), "demo");
        assert_eq!(repo_name("demo"), "demo");
    }

    #[test]
    fn rendered_page_always_closes_its_tags() {
        let html = render_card(&crate::domain::RadarCard {
            repo_id: "x".to_string(),
            fingerprint: "a".repeat(64),
            generated_at: "ahora".to_string(),
            from_cache: false,
            facts: crate::domain::RepoFacts::default(),
        });
        assert!(html.starts_with("<!doctype html>"));
        assert!(html.ends_with("</html>\n"));
    }
}
