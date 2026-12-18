pub mod api;
pub mod app;
pub mod config;
pub mod escape;
pub mod html;
pub mod http;
pub mod layout;
pub mod pages;
pub mod server;
pub mod status;

/// El parser CLI vive en `interfaces::cli`; se mantiene también como
/// `web::cli` por compatibilidad con consumidores existentes.
pub use crate::interfaces::cli;

pub use api::api_respond;
pub use config::{resolve_data_dir, WebConfig, DEFAULT_PORT};
pub use escape::escape_html;
pub use html::render_card;
pub use http::{parse_request, Request, RequestError, MAX_REQUEST_BYTES};
pub use server::serve;
pub use status::{fixed_error_body, status_for};
