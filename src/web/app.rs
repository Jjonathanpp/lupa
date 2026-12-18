use crate::cache;
use crate::dossier;
use crate::errors::LupaError;
use crate::evidence::hex;
use crate::explanation::{explain_cached, Consent, ExplanationError};
use crate::git::GitProvider;
use crate::ledger;
use crate::llm;
use crate::radar;
use crate::redaction::redact;
use crate::review::MAX_DOSSIER_CHARS;
use crate::strict;
use crate::summary;
use crate::web::config::WebConfig;
use crate::web::html::render_card;
use crate::web::http::{Request, Response};
use crate::web::pages::{
    render_explain_page, render_explanation_page, render_history, render_summary_page,
};
use crate::web::status::{fixed_error_body, reason_for, status_for};
use sha2::{Digest, Sha256};

/// Punto único de despacho de la web local. Las rutas y métodos ya fueron
/// validados por `parse_request`; aquí solo se ejecutan acciones fijas.
pub fn respond(request: &Request, config: &WebConfig, git: &GitProvider) -> Response {
    match (request.method.as_str(), request.path.as_str()) {
        ("GET", "/") => radar_response(config, git),
        ("GET", "/historial") => history_response(config),
        ("GET", "/resumen") => summary_response(request, config, git),
        ("GET", "/explicar") => explain_preview_response(config, git),
        ("POST", "/explicar") => explain_submit_response(request, config, git),
        _ => Response::text(404, "Not Found", "not found\n"),
    }
}

fn error_response(error: &LupaError) -> Response {
    let status = status_for(error);
    Response::text(status, reason_for(status), fixed_error_body(error))
}

fn radar_response(config: &WebConfig, git: &GitProvider) -> Response {
    match cache::load_or_build(&config.repo, git, &config.data_dir, || {
        radar::build_card(&config.repo, git)
    }) {
        Ok(card) => Response::html(render_card(&card)),
        Err(error) => error_response(&error),
    }
}

fn history_response(config: &WebConfig) -> Response {
    let repo_id = config.repo.to_string_lossy();
    match ledger::read(&config.data_dir) {
        Ok(entries) => Response::html(render_history(&repo_id, &entries)),
        Err(error) => error_response(&error),
    }
}

fn field<'a>(pairs: &'a [(String, String)], key: &str) -> Option<&'a str> {
    pairs
        .iter()
        .find(|(name, _)| name == key)
        .map(|(_, value)| value.as_str())
}

fn summary_response(request: &Request, config: &WebConfig, git: &GitProvider) -> Response {
    let repo_id = config.repo.to_string_lossy();
    if request.query.is_empty() {
        return Response::html(render_summary_page(&repo_id, "", "HEAD", None, None, None));
    }
    let from = field(&request.query, "from").map(str::trim).unwrap_or("");
    let to = field(&request.query, "to").map(str::trim).unwrap_or("");
    if from.is_empty() || to.is_empty() {
        return summary_error(
            &repo_id,
            "Indica las dos referencias (desde y hasta) para generar el resumen.",
        );
    }
    let built = match summary::build(&config.repo, git, from, to) {
        Ok(built) => built,
        Err(LupaError::InvalidRepo(_)) => {
            return summary_error(
                &repo_id,
                "No se pudo generar el resumen: alguna referencia no es válida o no existe.",
            );
        }
        Err(error) => return error_response(&error),
    };
    let detail = redact(&summary::ledger_detail(from, to, &built));
    if let Err(error) = ledger::append(&config.data_dir, "export", &detail) {
        return error_response(&error);
    }
    Response::html(render_summary_page(
        &repo_id,
        from,
        to,
        Some(&built.markdown),
        None,
        None,
    ))
}

fn summary_error(repo_id: &str, message: &str) -> Response {
    Response::html_status(
        400,
        render_summary_page(repo_id, "", "", None, Some(message), None),
    )
}

struct Preview {
    fingerprint: String,
    dossier: String,
    token: String,
}

fn load_preview(config: &WebConfig, git: &GitProvider) -> Result<Preview, LupaError> {
    let card = cache::load_or_build(&config.repo, git, &config.data_dir, || {
        radar::build_card(&config.repo, git)
    })?;
    let dossier = dossier::build(&card, MAX_DOSSIER_CHARS);
    let token = preview_token(&card.fingerprint, &dossier);
    Ok(Preview {
        fingerprint: card.fingerprint,
        dossier,
        token,
    })
}

/// Token local de un solo uso lógico: ata el formulario a la huella y al
/// dossier exactos. Si el repo cambia entre la vista previa y el POST, deja
/// de coincidir y la petición se rechaza sin leer la caché ni abrir la red.
fn preview_token(fingerprint: &str, dossier: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"lupa-web-explain-token-v1");
    for field in [fingerprint, dossier] {
        hasher.update((field.len() as u64).to_be_bytes());
        hasher.update(field.as_bytes());
    }
    hex(&hasher.finalize())
}

fn explain_preview_response(config: &WebConfig, git: &GitProvider) -> Response {
    let repo_id = config.repo.to_string_lossy();
    match load_preview(config, git) {
        Ok(preview) => Response::html(render_explain_page(
            &repo_id,
            &preview.token,
            &preview.fingerprint,
            &preview.dossier,
            None,
            None,
        )),
        Err(error) => error_response(&error),
    }
}

fn explain_submit_response(request: &Request, config: &WebConfig, git: &GitProvider) -> Response {
    let repo_id = config.repo.to_string_lossy();
    let preview = match load_preview(config, git) {
        Ok(preview) => preview,
        Err(error) => return error_response(&error),
    };
    if field(&request.form, "consent") != Some("yes") {
        let page = render_explain_page(
            &repo_id,
            &preview.token,
            &preview.fingerprint,
            &preview.dossier,
            Some("Falta el consentimiento explícito: marca la casilla para enviar el dossier."),
            None,
        );
        return Response::html_status(400, page);
    }
    let posted_token = field(&request.form, "token").unwrap_or("");
    let posted_fingerprint = field(&request.form, "fingerprint").unwrap_or("");
    if posted_token != preview.token || posted_fingerprint != preview.fingerprint {
        let page = render_explain_page(
            &repo_id,
            &preview.token,
            &preview.fingerprint,
            &preview.dossier,
            Some(
                "El repositorio o el dossier cambiaron desde la vista previa. Revisa el contenido actualizado y vuelve a confirmar.",
            ),
            None,
        );
        return Response::html_status(409, page);
    }

    let consent = Consent::for_dossier(&preview.dossier);
    let raw = match explain_cached(
        &config.data_dir,
        &preview.fingerprint,
        Some(consent),
        &preview.dossier,
        &llm::tcp_transport,
    ) {
        Ok(text) => text,
        Err(error) => return explanation_error_response(&repo_id, &preview, &error),
    };
    let validated = strict::validate_text_with_dossier(&config.repo, &raw, &preview.dossier);
    let short: String = preview.fingerprint.chars().take(12).collect();
    let detail = format!("explicación validada · huella {short}");
    if let Err(error) = ledger::append(&config.data_dir, "explain", &detail) {
        return error_response(&error);
    }
    Response::html(render_explanation_page(&repo_id, &validated, None))
}

fn explanation_error_response(
    repo_id: &str,
    preview: &Preview,
    error: &ExplanationError,
) -> Response {
    let status = match error {
        ExplanationError::ConsentRequired | ExplanationError::RemoteEndpoint => 400,
        ExplanationError::CacheUnavailable => 500,
        ExplanationError::MissingApiKey | ExplanationError::ServerMissing => 503,
    };
    let message = error.to_string();
    let message = message.trim();
    let page = render_explain_page(
        repo_id,
        &preview.token,
        &preview.fingerprint,
        &preview.dossier,
        Some(message),
        None,
    );
    Response::html_status(status, page)
}
