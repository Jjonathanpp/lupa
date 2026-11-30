use crate::domain::{Claim, EvidenceRef, RadarCard, RiskFacts};
use crate::evidence::render as render_evidence;
use crate::web::escape::escape_html;

const HEAD: &str = r#"<!doctype html>
<html lang="es">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Radar · lupa</title>
<style>
:root{--bg:#020617;--card:#0E1223;--line:#334155;--text:#F8FAFC;--muted:#94A3B8;--accent:#22C55E}
*{box-sizing:border-box}
body{margin:0;padding:2rem 1rem;background:var(--bg);color:var(--text);font-family:"JetBrains Mono","IBM Plex Sans",ui-monospace,monospace;line-height:1.6}
main{max-width:60rem;margin:0 auto}
h1{color:var(--accent);font-size:clamp(1.8rem,4vw,2.6rem);margin:0 0 .25rem}
h2{color:var(--accent);font-size:1rem;letter-spacing:.08em;margin:0 0 .5rem}
p{margin:.35rem 0}
.meta{color:var(--muted);font-size:.85rem;margin-bottom:1.5rem}
section{background:var(--card);border:1px solid var(--line);border-radius:.5rem;padding:1rem;margin:0 0 1rem}
ul{margin:0;padding-left:1.2rem}
li{margin:.25rem 0}
.cite{color:var(--muted);font-size:.85rem}
:focus-visible{outline:2px solid var(--accent);outline-offset:2px}
</style>
</head>
<body>
"#;

const FOOT: &str = "</body>\n</html>\n";

pub fn render_card(card: &RadarCard) -> String {
    let mut out = String::from(HEAD);
    out.push_str(&format!(
        "<main data-cache=\"{}\" data-fingerprint=\"{}\">\n",
        cache_state(card.from_cache),
        escape_html(&card.fingerprint)
    ));
    out.push_str("<h1>Radar</h1>\n");
    out.push_str(&format!(
        "<p class=\"meta\">repo: {} · generado: {} · huella: {}</p>\n",
        escape_html(&card.repo_id),
        escape_html(&card.generated_at),
        escape_html(&card.fingerprint)
    ));

    render_git(&mut out, &card.facts.git);
    render_claims(&mut out, "Lenguajes", &card.facts.languages);
    render_manifests(&mut out, &card.facts.manifests);
    if let Some(license) = &card.facts.license {
        render_claims(&mut out, "Licencia", std::slice::from_ref(license));
    }
    render_claims(&mut out, "Arranque", &card.facts.start_commands);
    render_claims(&mut out, "Pruebas", &card.facts.tests_detected);
    render_claims(&mut out, "CI", &card.facts.ci_detected);
    render_risks(&mut out, &card.facts.risks);
    render_folder(&mut out, &card.facts.folder_map);
    render_claims(&mut out, "Archivos clave", &card.facts.key_files);

    out.push_str("</main>\n");
    out.push_str(FOOT);
    out
}

fn cache_state(from_cache: bool) -> &'static str {
    if from_cache {
        "hit"
    } else {
        "miss"
    }
}

fn render_git(out: &mut String, git: &crate::domain::GitFacts) {
    out.push_str("<section><h2>Git</h2><ul>\n");
    let rows = [
        ("rama", git.branch.as_str()),
        ("HEAD", git.head.as_str()),
        ("último commit", git.last_commit_subject.as_str()),
        ("commits", &git.commit_count.to_string()),
        ("cambios sin confirmar", if git.dirty { "sí" } else { "no" }),
    ];
    for (label, value) in rows {
        out.push_str(&format!(
            "<li>{}: {}</li>\n",
            escape_html(label),
            escape_html(value)
        ));
    }
    out.push_str("</ul></section>\n");
}

fn render_claims(out: &mut String, title: &str, claims: &[Claim]) {
    if claims.is_empty() {
        return;
    }
    out.push_str(&format!("<section><h2>{}</h2><ul>\n", escape_html(title)));
    for claim in claims {
        out.push_str(&format!("<li>{}", escape_html(&claim.text)));
        push_evidence(out, &claim.evidence);
        out.push_str("</li>\n");
    }
    out.push_str("</ul></section>\n");
}

fn push_evidence(out: &mut String, references: &[EvidenceRef]) {
    if references.is_empty() {
        return;
    }
    out.push_str(" <span class=\"cite\">(");
    for (index, reference) in references.iter().enumerate() {
        if index > 0 {
            out.push_str(", ");
        }
        out.push_str(&escape_html(&render_evidence(reference)));
    }
    out.push_str(")</span>");
}

fn render_manifests(out: &mut String, items: &[crate::domain::ManifestInfo]) {
    if items.is_empty() {
        return;
    }
    out.push_str("<section><h2>Manifiestos</h2><ul>\n");
    for item in items {
        let reference = EvidenceRef {
            path: item.path.clone(),
            line: Some(item.line),
        };
        out.push_str(&format!(
            "<li>{} <span class=\"cite\">({})</span></li>\n",
            escape_html(&item.kind),
            escape_html(&render_evidence(&reference))
        ));
    }
    out.push_str("</ul></section>\n");
}

fn render_risks(out: &mut String, risks: &[RiskFacts]) {
    if risks.is_empty() {
        return;
    }
    out.push_str("<section><h2>Riesgos</h2><ul>\n");
    for risk in risks {
        out.push_str(&format!(
            "<li>{:?} · {:?}: {}",
            risk.severity,
            risk.kind,
            escape_html(&risk.message)
        ));
        push_evidence(out, &risk.evidence);
        out.push_str("</li>\n");
    }
    out.push_str("</ul></section>\n");
}

fn render_folder(out: &mut String, nodes: &[crate::domain::FolderNode]) {
    if nodes.is_empty() {
        return;
    }
    out.push_str("<section><h2>Mapa de carpetas</h2><ul>\n");
    for node in nodes {
        out.push_str(&format!(
            "<li>{}: {}</li>\n",
            escape_html(&node.path),
            escape_html(&node.note)
        ));
    }
    out.push_str("</ul></section>\n");
}

#[cfg(test)]
mod tests {
    use super::{cache_state, render_card};

    #[test]
    fn cache_state_has_exactly_two_values() {
        assert_eq!(cache_state(false), "miss");
        assert_eq!(cache_state(true), "hit");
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
