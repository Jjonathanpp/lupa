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
use crate::web::http::{Request, RequestError, Response};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::result::Result as StdResult;

#[derive(Serialize)]
struct ApiErrorResponse {
    error: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    status: Option<u16>,
}

fn api_error_response(error: &LupaError) -> Response {
    let status = crate::web::status::status_for(error);
    api_error(status, &error.to_string(), None)
}

/// Respuesta de error JSON uniforme para la API.
pub fn api_error(status: u16, message: &str, extra_header: Option<&'static str>) -> Response {
    let mut response = Response::json(
        status,
        &ApiErrorResponse {
            error: message.to_string(),
            status: Some(status),
        },
    );
    if let Some(header) = extra_header {
        response.extra_header = header;
    }
    response
}

/// Cabecera Allow que corresponde a cada endpoint conocido de la API.
pub fn allow_header_for(path: &str) -> Option<&'static str> {
    match path {
        "/api/radar" | "/api/history" | "/api/health" => Some("Allow: GET\r\n"),
        "/api/summary" => Some("Allow: POST\r\n"),
        "/api/explain" => Some("Allow: GET, POST\r\n"),
        _ => None,
    }
}

/// Traduce un error del parser HTTP a la respuesta JSON que espera /api/*.
/// Devuelve None si la ruta no pertenece a la API.
pub fn api_request_error_response(error: RequestError, path: &str) -> Option<Response> {
    if !path.starts_with("/api/") {
        return None;
    }
    let (status, message) = match error {
        RequestError::Malformed => (400, "Solicitud JSON no válida"),
        RequestError::MethodNotAllowed => (405, "Método no permitido"),
        RequestError::NotFound => (404, "API endpoint not found"),
        RequestError::TooLarge => (431, "Cabeceras de la solicitud demasiado grandes"),
        RequestError::PayloadTooLarge => (413, "El cuerpo de la solicitud es demasiado grande"),
        RequestError::UnsupportedMediaType => {
            (415, "Content-Type no soportado; usa application/json")
        }
        RequestError::Forbidden => (403, "Origen no permitido"),
    };
    let allow = if matches!(error, RequestError::MethodNotAllowed) {
        Some(allow_header_for(path).unwrap_or("Allow: GET, POST\r\n"))
    } else {
        None
    };
    Some(api_error(status, message, allow))
}

#[derive(Serialize)]
struct RadarApiResponse {
    repo_id: String,
    fingerprint: String,
    generated_at: String,
    from_cache: bool,
    facts: RadarFacts,
}

#[derive(Serialize)]
struct RadarFacts {
    languages: Vec<ClaimApi>,
    #[serde(skip_serializing_if = "Option::is_none")]
    license: Option<ClaimApi>,
    manifests: Vec<ManifestApi>,
    entry_points: Vec<ClaimApi>,
    start_commands: Vec<ClaimApi>,
    tests_detected: Vec<ClaimApi>,
    ci_detected: Vec<ClaimApi>,
    key_files: Vec<ClaimApi>,
    risks: Vec<RiskApi>,
    folder_map: Vec<FolderApi>,
    git: GitApi,
}

#[derive(Serialize)]
struct ClaimApi {
    text: String,
    evidence: Vec<EvidenceApi>,
}

#[derive(Serialize)]
struct EvidenceApi {
    path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    line: Option<u32>,
}

#[derive(Serialize)]
struct ManifestApi {
    kind: String,
    path: String,
    line: u32,
}

#[derive(Serialize)]
struct FolderApi {
    path: String,
    note: String,
}

#[derive(Serialize)]
struct RiskApi {
    kind: String,
    message: String,
    severity: String,
    evidence: Vec<EvidenceApi>,
}

#[derive(Serialize)]
struct GitApi {
    branch: String,
    head: String,
    head_full: String,
    last_commit_subject: String,
    commit_count: u32,
    dirty: bool,
}

fn convert_radar_card(card: &crate::domain::RadarCard) -> RadarApiResponse {
    let facts = &card.facts;
    RadarApiResponse {
        repo_id: card.repo_id.clone(),
        fingerprint: card.fingerprint.clone(),
        generated_at: card.generated_at.clone(),
        from_cache: card.from_cache,
        facts: RadarFacts {
            languages: facts.languages.iter().map(convert_claim).collect(),
            license: facts.license.as_ref().map(convert_claim),
            manifests: facts
                .manifests
                .iter()
                .map(|m| ManifestApi {
                    kind: m.kind.clone(),
                    path: m.path.clone(),
                    line: m.line,
                })
                .collect(),
            entry_points: facts.entry_points.iter().map(convert_claim).collect(),
            start_commands: facts.start_commands.iter().map(convert_claim).collect(),
            tests_detected: facts.tests_detected.iter().map(convert_claim).collect(),
            ci_detected: facts.ci_detected.iter().map(convert_claim).collect(),
            key_files: facts.key_files.iter().map(convert_claim).collect(),
            risks: facts.risks.iter().map(convert_risk).collect(),
            folder_map: facts
                .folder_map
                .iter()
                .map(|n| FolderApi {
                    path: n.path.clone(),
                    note: n.note.clone(),
                })
                .collect(),
            git: GitApi {
                branch: facts.git.branch.clone(),
                head: facts.git.head.clone(),
                head_full: facts.git.head_full.clone(),
                last_commit_subject: facts.git.last_commit_subject.clone(),
                commit_count: facts.git.commit_count,
                dirty: facts.git.dirty,
            },
        },
    }
}

fn convert_claim(claim: &crate::domain::Claim) -> ClaimApi {
    ClaimApi {
        text: claim.text.clone(),
        evidence: claim.evidence.iter().map(convert_evidence).collect(),
    }
}

fn convert_evidence(ev: &crate::domain::EvidenceRef) -> EvidenceApi {
    EvidenceApi {
        path: ev.path.clone(),
        line: ev.line,
    }
}

fn convert_risk(risk: &crate::domain::RiskFacts) -> RiskApi {
    RiskApi {
        kind: format!("{:?}", risk.kind).to_lowercase(),
        message: risk.message.clone(),
        severity: format!("{:?}", risk.severity).to_lowercase(),
        evidence: risk.evidence.iter().map(convert_evidence).collect(),
    }
}

#[derive(Serialize)]
struct HistoryApiResponse {
    entries: Vec<LedgerEntryApi>,
}

#[derive(Serialize)]
struct LedgerEntryApi {
    action: String,
    detail: String,
    hash: String,
}

fn convert_ledger_entry(entry: &crate::ledger::LedgerEntry) -> LedgerEntryApi {
    LedgerEntryApi {
        action: entry.action.clone(),
        detail: crate::redaction::redact(&entry.detail),
        hash: entry.hash.clone(),
    }
}

#[derive(Serialize)]
struct SummaryApiResponse {
    markdown: String,
    commits: usize,
    files: usize,
    findings: usize,
}

#[derive(Serialize)]
struct ExplainPreviewApiResponse {
    fingerprint: String,
    dossier: String,
    token: String,
}

#[derive(Serialize)]
struct ExplainSubmitApiResponse {
    validated: String,
}

/// Dispatcher para la API JSON (/api/*)
pub fn api_respond(request: &Request, config: &WebConfig, git: &GitProvider) -> Response {
    match (request.method.as_str(), request.path.as_str()) {
        ("GET", "/api/radar") => api_radar_response(config, git),
        ("GET", "/api/history") => api_history_response(config),
        ("POST", "/api/summary") => api_summary_response(request, config, git),
        ("GET", "/api/explain") => api_explain_preview_response(config, git),
        ("POST", "/api/explain") => api_explain_submit_response(request, config, git),
        ("GET", "/api/health") => Response::json(200, &serde_json::json!({ "status": "ok" })),
        (_, path) if allow_header_for(path).is_some() => api_error(
            405,
            "Método no permitido",
            allow_header_for(path),
        ),
        _ => api_error(404, "API endpoint not found", None),
    }
}

fn api_radar_response(config: &WebConfig, git: &GitProvider) -> Response {
    match cache::load_or_build(&config.repo, git, &config.data_dir, || {
        radar::build_card(&config.repo, git)
    }) {
        Ok(card) => Response::json(200, &convert_radar_card(&card)),
        Err(error) => api_error_response(&error),
    }
}

fn api_history_response(config: &WebConfig) -> Response {
    match ledger::read(&config.data_dir) {
        Ok(entries) => Response::json(
            200,
            &HistoryApiResponse {
                entries: entries.iter().map(convert_ledger_entry).collect(),
            },
        ),
        Err(error) => api_error_response(&error),
    }
}

fn field<'a>(pairs: &'a [(String, String)], key: &str) -> Option<&'a str> {
    pairs
        .iter()
        .find(|(name, _)| name == key)
        .map(|(_, value)| value.as_str())
}

fn api_summary_response(request: &Request, config: &WebConfig, git: &GitProvider) -> Response {
    let from = field(&request.form, "from").map(str::trim).unwrap_or("");
    let to = field(&request.form, "to").map(str::trim).unwrap_or("");
    if from.is_empty() || to.is_empty() {
        return api_error(
            400,
            "Indica las dos referencias (desde y hasta) para generar el resumen.",
            None,
        );
    }
    let built = match summary::build(&config.repo, git, from, to) {
        Ok(built) => built,
        Err(LupaError::InvalidRepo(_)) => {
            return api_error(
                400,
                "No se pudo generar el resumen: alguna referencia no es válida o no existe.",
                None,
            );
        }
        Err(error) => return api_error_response(&error),
    };
    let detail = redact(&summary::ledger_detail(from, to, &built));
    if let Err(error) = ledger::append(&config.data_dir, "export", &detail) {
        return api_error_response(&error);
    }
    Response::json(
        200,
        &SummaryApiResponse {
            markdown: built.markdown,
            commits: built.commits,
            files: built.files,
            findings: built.findings,
        },
    )
}

struct Preview {
    fingerprint: String,
    dossier: String,
    token: String,
}

fn load_preview(config: &WebConfig, git: &GitProvider) -> StdResult<Preview, LupaError> {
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

fn preview_token(fingerprint: &str, dossier: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"lupa-web-explain-token-v1");
    for field in [fingerprint, dossier] {
        hasher.update((field.len() as u64).to_be_bytes());
        hasher.update(field.as_bytes());
    }
    hex(&hasher.finalize())
}

fn api_explain_preview_response(config: &WebConfig, git: &GitProvider) -> Response {
    match load_preview(config, git) {
        Ok(preview) => Response::json(
            200,
            &ExplainPreviewApiResponse {
                fingerprint: preview.fingerprint,
                dossier: preview.dossier,
                token: preview.token,
            },
        ),
        Err(error) => api_error_response(&error),
    }
}

fn api_explain_submit_response(
    request: &Request,
    config: &WebConfig,
    git: &GitProvider,
) -> Response {
    let preview = match load_preview(config, git) {
        Ok(preview) => preview,
        Err(error) => return api_error_response(&error),
    };
    if field(&request.form, "consent") != Some("yes") {
        return api_error(
            400,
            "Falta el consentimiento explícito: marca la casilla para enviar el dossier.",
            None,
        );
    }
    let posted_token = field(&request.form, "token").unwrap_or("");
    let posted_fingerprint = field(&request.form, "fingerprint").unwrap_or("");
    if posted_token != preview.token || posted_fingerprint != preview.fingerprint {
        return api_error(
            409,
            "El repositorio o el dossier cambiaron desde la vista previa. Revisa el contenido actualizado y vuelve a confirmar.",
            None,
        );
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
        Err(error) => return api_explanation_error_response(&error),
    };
    let validated = strict::validate_text_with_dossier(&config.repo, &raw, &preview.dossier);
    let short: String = preview.fingerprint.chars().take(12).collect();
    let detail = format!("explicación validada · huella {short}");
    if let Err(error) = ledger::append(&config.data_dir, "explain", &detail) {
        return api_error_response(&error);
    }
    Response::json(200, &ExplainSubmitApiResponse { validated })
}

fn api_explanation_error_response(error: &ExplanationError) -> Response {
    let (status, message) = match error {
        ExplanationError::ConsentRequired => (400, "Consentimiento requerido"),
        ExplanationError::RemoteEndpoint => (400, "Endpoint remoto no permitido"),
        ExplanationError::CacheUnavailable => (500, "Caché no disponible"),
        ExplanationError::MissingApiKey => (503, "Falta la API key de FreeLLMAPI"),
        ExplanationError::ServerMissing => (503, "Servidor de IA local no disponible"),
    };
    api_error(status, message, None)
}
