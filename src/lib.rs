//! lupa — radar local de repositorios git.
//!
//! Arquitectura por capas (inspirada en proyectos como Finza, sin copiar su
//! código):
//! - `domain`: modelos y errores puros, sin E/S.
//! - `application`: casos de uso y servicios (radar, resumen, checks, revisión,
//!   explicación, caché lógica, dossier, exportación).
//! - `infrastructure`: adaptadores de E/S (git, FreeLLMAPI, sistema de archivos,
//!   evidencia, redacción, ledger, huellas).
//! - `interfaces`: puntos de entrada (CLI, panel de líneas, TUI y web).
//!
//! Las rutas históricas (`lupa::cache`, `lupa::git`, `lupa::web`, ...) siguen
//! disponibles mediante re-exportaciones para no romper consumidores ni tests.

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod interfaces;

// Re-exportaciones de compatibilidad de la capa de aplicación.
pub use application::{
    cache, checks, doctor, dossier, explain_cli, explanation, export, radar, review, strict,
    summary,
};

// Re-exportaciones de dominio e infraestructura.
pub use domain::errors;
pub use infrastructure::{
    cache_guard, evidence, explanation_cache, facts, fingerprint, git, ledger, llm, redaction, repo,
};

// Re-exportaciones de interfaces de entrada.
pub use interfaces::panel;
pub use interfaces::tui;
pub use interfaces::web;
