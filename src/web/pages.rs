use crate::ledger::LedgerEntry;
use crate::redaction::redact;
use crate::web::escape::escape_html;
use crate::web::layout::{document_end, document_start, nav, repo_name};

fn action_key(action: &str) -> &'static str {
    match action {
        "explain" => "explain",
        "export" => "export",
        _ => "other",
    }
}

fn action_label(action: &str) -> String {
    match action {
        "explain" => "Explicación IA".to_string(),
        "export" => "Resumen PR".to_string(),
        "review" => "Revisión".to_string(),
        "checks" => "Chequeos".to_string(),
        other => redact(other),
    }
}

fn short_hash(hash: &str) -> String {
    hash.chars().take(12).collect()
}

/// Página de historial local: entradas del ledger, más recientes primero.
/// Todo el texto se redacta y se escapa antes de salir al HTML.
pub fn render_history(repo_id: &str, entries: &[LedgerEntry]) -> String {
    let mut out = document_start("Historial — lupa");
    out.push_str("<main data-page=\"historial\">\n");
    out.push_str(&nav("historial"));
    out.push_str("<header class=\"page-head\">\n<p class=\"eyebrow\">Actividad local</p>\n");
    out.push_str(&format!(
        "<h1>Historial <span class=\"repo-name\">{}</span></h1>\n",
        escape_html(repo_name(repo_id))
    ));
    out.push_str("<p class=\"lead\">Registro append-only guardado fuera del repositorio. Cada entrada lleva un hash de integridad; las líneas corruptas o incompletas se descartan al leer.</p>\n</header>\n");

    out.push_str("<div class=\"stats\">\n");
    out.push_str(&format!(
        "<div class=\"stat\"><span class=\"stat-value\">{}</span><span class=\"stat-label\">entradas</span></div>\n",
        entries.len()
    ));
    let explains = entries
        .iter()
        .filter(|entry| entry.action == "explain")
        .count();
    let exports = entries
        .iter()
        .filter(|entry| entry.action == "export")
        .count();
    out.push_str(&format!(
        "<div class=\"stat\"><span class=\"stat-value\">{explains}</span><span class=\"stat-label\">explicaciones</span></div>\n"
    ));
    out.push_str(&format!(
        "<div class=\"stat\"><span class=\"stat-value\">{exports}</span><span class=\"stat-label\">resúmenes PR</span></div>\n"
    ));
    out.push_str("</div>\n");

    if entries.is_empty() {
        out.push_str("<div class=\"empty-panel\"><h2>Sin actividad todavía</h2><p class=\"empty\">Genera una explicación con consentimiento o un resumen de PR y aparecerá aquí.</p>\n<div class=\"actions\"><a class=\"btn\" href=\"/explicar\">Generar explicación</a><a class=\"btn secondary\" href=\"/resumen\">Crear resumen PR</a></div></div>\n");
    } else {
        out.push_str("<section><h2>Entradas</h2>\n<ol class=\"history-list\">\n");
        for entry in entries.iter().rev() {
            let key = action_key(&entry.action);
            let label = escape_html(&action_label(&entry.action));
            let detail = escape_html(&redact(&entry.detail));
            let hash = escape_html(&short_hash(&entry.hash));
            let action = escape_html(&redact(&entry.action));
            out.push_str(&format!(
                "<li class=\"entry\" data-action=\"{action}\"><span class=\"entry-dot {key}\" aria-hidden=\"true\"></span><div class=\"entry-body\"><div class=\"entry-top\"><span class=\"action-pill\">{label}</span><code class=\"entry-hash\" title=\"hash de integridad\">{hash}</code></div><p>{detail}</p></div></li>\n"
            ));
        }
        out.push_str("</ol></section>\n");
    }
    out.push_str(&document_end(
        "Historial append-only — servido solo en tu equipo",
    ));
    out
}

/// Página de resumen PR: formulario GET con refs y, si se generó, el
/// Markdown escapado en un bloque preformateado listo para copiar.
pub fn render_summary_page(
    repo_id: &str,
    from: &str,
    to: &str,
    markdown: Option<&str>,
    error: Option<&str>,
    notice: Option<&str>,
) -> String {
    let mut out = document_start("Resumen PR — lupa");
    out.push_str("<main data-page=\"resumen\">\n");
    out.push_str(&nav("resumen"));
    out.push_str("<header class=\"page-head\">\n<p class=\"eyebrow\">Entrega</p>\n");
    out.push_str(&format!(
        "<h1>Resumen PR <span class=\"repo-name\">{}</span></h1>\n",
        escape_html(repo_name(repo_id))
    ));
    out.push_str("<p class=\"lead\">Genera un resumen determinista en Markdown para el rango de refs: commits, archivos cambiados, hallazgos y plan de pruebas. No llama a IA.</p>\n</header>\n");

    if let Some(message) = error {
        out.push_str(&format!(
            "<p class=\"notice danger\" role=\"alert\">{}</p>\n",
            escape_html(message)
        ));
    }
    if let Some(message) = notice {
        out.push_str(&format!(
            "<p class=\"notice warn\">{}</p>\n",
            escape_html(message)
        ));
    }

    out.push_str("<form class=\"form-card\" method=\"get\" action=\"/resumen\">\n<div class=\"field-row\">\n");
    out.push_str(&format!(
        "<label class=\"field\"><span>Desde (ref)</span><input type=\"text\" name=\"from\" value=\"{}\" placeholder=\"main\" maxlength=\"200\" required spellcheck=\"false\" autocomplete=\"off\"></label>\n",
        escape_html(from)
    ));
    out.push_str(&format!(
        "<label class=\"field\"><span>Hasta (ref)</span><input type=\"text\" name=\"to\" value=\"{}\" placeholder=\"HEAD\" maxlength=\"200\" required spellcheck=\"false\" autocomplete=\"off\"></label>\n",
        escape_html(to)
    ));
    out.push_str(
        "</div>\n<button class=\"btn\" type=\"submit\">Generar resumen</button>\n</form>\n",
    );

    if let Some(text) = markdown {
        out.push_str("<section class=\"result-panel\"><div class=\"result-head\"><h2>Vista previa</h2><span class=\"badge ok\">Markdown listo para copiar</span></div>\n");
        out.push_str(&format!(
            "<pre class=\"summary-md\">{}</pre></section>\n",
            escape_html(text)
        ));
        out.push_str("<div class=\"actions\"><a class=\"btn secondary\" href=\"/historial\">Ver historial</a><a class=\"btn secondary\" href=\"/\">Volver al Radar</a></div>\n");
    }
    out.push_str(&document_end(
        "Resumen PR determinista — sin IA — servido solo en tu equipo",
    ));
    out
}

/// Página de explicación: muestra el dossier redactado exacto y exige
/// consentimiento explícito mediante una casilla antes de enviarlo.
pub fn render_explain_page(
    repo_id: &str,
    token: &str,
    fingerprint: &str,
    dossier: &str,
    error: Option<&str>,
    notice: Option<&str>,
) -> String {
    let short: String = fingerprint.chars().take(12).collect();
    let mut out = document_start("Explicación IA — lupa");
    out.push_str("<main data-page=\"explicar\">\n");
    out.push_str(&nav("explicar"));
    out.push_str(
        "<header class=\"page-head\">\n<p class=\"eyebrow\">IA local con citas estrictas</p>\n",
    );
    out.push_str(&format!(
        "<h1>Explicación IA <span class=\"repo-name\">{}</span></h1>\n",
        escape_html(repo_name(repo_id))
    ));
    out.push_str("<p class=\"lead\">Revisa el dossier redactado que se enviará a FreeLLMAPI en <code>127.0.0.1:31415</code>. FreeLLMAPI lo enruta a proveedores gratuitos de terceros, así que solo se envía si marcas la casilla. Cada afirmación sin cita verificable se muestra como «no lo sé».</p>\n</header>\n");

    if let Some(message) = error {
        out.push_str(&format!(
            "<p class=\"notice danger\" role=\"alert\">{}</p>\n",
            escape_html(message)
        ));
    }
    if let Some(message) = notice {
        out.push_str(&format!(
            "<p class=\"notice warn\">{}</p>\n",
            escape_html(message)
        ));
    }

    out.push_str("<section class=\"panel\"><div class=\"result-head\"><h2>Dossier que se enviará</h2><span class=\"badge info\">redactado</span></div>\n");
    out.push_str(&format!(
        "<p class=\"meta\">Huella {} · límite 12.000 caracteres · sin rutas absolutas ni secretos conocidos</p>\n",
        escape_html(&short)
    ));
    out.push_str(&format!(
        "<pre class=\"dossier\">{}</pre></section>\n",
        escape_html(dossier)
    ));

    out.push_str("<form class=\"form-card\" method=\"post\" action=\"/explicar\">\n");
    out.push_str(&format!(
        "<input type=\"hidden\" name=\"token\" value=\"{}\" autocomplete=\"off\">\n",
        escape_html(token)
    ));
    out.push_str(&format!(
        "<input type=\"hidden\" name=\"fingerprint\" value=\"{}\" autocomplete=\"off\">\n",
        escape_html(fingerprint)
    ));
    out.push_str("<label class=\"check\"><input type=\"checkbox\" name=\"consent\" value=\"yes\" required><span>Acepto que lupa envíe este dossier redactado a FreeLLMAPI en <code>127.0.0.1:31415</code>, que lo enruta a proveedores gratuitos de terceros. Confirmo que revisé el contenido de arriba.</span></label>\n");
    out.push_str("<button class=\"btn\" type=\"submit\">Generar explicación</button>\n</form>\n");
    out.push_str("<p class=\"meta\">El modelo no escribe archivos, no hace commits y no hace push. La caché local evita reenviar el mismo dossier.</p>\n");
    out.push_str(&document_end(
        "Explicación local con consentimiento — servida solo en tu equipo",
    ));
    out
}

/// Resultado de una explicación ya validada por strict::validate_text.
pub fn render_explanation_page(repo_id: &str, validated: &str, notice: Option<&str>) -> String {
    let mut out = document_start("Explicación IA — lupa");
    out.push_str("<main data-page=\"explicacion\">\n");
    out.push_str(&nav("explicar"));
    out.push_str("<header class=\"page-head\">\n<p class=\"eyebrow\">Resultado</p>\n");
    out.push_str(&format!(
        "<h1>Explicación IA <span class=\"repo-name\">{}</span></h1>\n",
        escape_html(repo_name(repo_id))
    ));
    out.push_str("<p class=\"lead\">Texto devuelto por el modelo local y validado contra el dossier: cada línea con cita no verificable se reemplazó por «no lo sé».</p>\n</header>\n");

    if let Some(message) = notice {
        out.push_str(&format!(
            "<p class=\"notice warn\">{}</p>\n",
            escape_html(message)
        ));
    }

    out.push_str("<section class=\"result-panel\"><div class=\"result-head\"><h2>Resultado validado</h2><span class=\"badge ok\">citas verificadas</span></div>\n<div class=\"explanation\">\n");
    let lines: Vec<&str> = validated
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    if lines.is_empty() {
        out.push_str("<p class=\"empty\">no lo sé</p>\n");
    } else {
        for line in lines {
            out.push_str(&format!("<p>{}</p>\n", escape_html(line)));
        }
    }
    out.push_str("</div></section>\n");
    out.push_str("<div class=\"actions\"><a class=\"btn\" href=\"/explicar\">Pedir otra explicación</a><a class=\"btn secondary\" href=\"/historial\">Ver historial</a><a class=\"btn secondary\" href=\"/\">Volver al Radar</a></div>\n");
    out.push_str(&document_end(
        "Explicación validada — servida solo en tu equipo",
    ));
    out
}
