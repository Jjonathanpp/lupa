use crate::errors::LupaError;
use crate::explanation::{explain_cached, Consent, ExplanationError, CONSENT_REQUIRED};
use crate::git::GitProvider;
use std::io::{self, Write};
use std::path::Path;

/// Mismo presupuesto que el dossier del hito 2.
const MAX_DOSSIER_CHARS: usize = 12_000;

/// Superficie de aplicación para pedir una explicación local con transporte
/// inyectado. Los tests de contrato la usan sin red y sin Ollama.
pub fn run_explain<W: Write, E: Write>(
    repo: &Path,
    data_dir: &Path,
    approved: bool,
    transport: &dyn Fn(&str, &str) -> io::Result<String>,
    stdout: &mut W,
    stderr: &mut E,
) -> io::Result<i32> {
    if !approved {
        write!(stderr, "{CONSENT_REQUIRED}")?;
        return Ok(1);
    }

    let resolved = match crate::web::config::resolve_data_dir(repo, Some(data_dir), None, None) {
        Ok(path) => path,
        Err(error) => return write_lupa_error(stderr, &error),
    };
    let git = match GitProvider::new(repo) {
        Ok(git) => git,
        Err(error) => return write_lupa_error(stderr, &error),
    };
    let card = match crate::cache::load_or_build(repo, &git, &resolved, || {
        crate::radar::build_card(repo, &git)
    }) {
        Ok(card) => card,
        Err(error) => return write_lupa_error(stderr, &error),
    };

    let dossier = crate::dossier::build(&card, MAX_DOSSIER_CHARS);
    let consent = Consent::for_dossier(&dossier);
    let raw = match explain_cached(
        &resolved,
        &card.fingerprint,
        Some(consent),
        &dossier,
        transport,
    ) {
        Ok(text) => text,
        Err(error) => return write_explanation_error(stderr, &error),
    };

    let validated = crate::strict::validate_text(repo, &raw);
    writeln!(stdout, "{validated}")?;
    Ok(0)
}

fn write_lupa_error<E: Write>(stderr: &mut E, error: &LupaError) -> io::Result<i32> {
    writeln!(stderr, "{error}")?;
    Ok(error.exit_code())
}

/// Los mensajes fijos ya traen su salto final; no se duplica.
fn write_explanation_error<E: Write>(stderr: &mut E, error: &ExplanationError) -> io::Result<i32> {
    let text = error.to_string();
    if text.ends_with('\n') {
        write!(stderr, "{text}")?;
    } else {
        writeln!(stderr, "{text}")?;
    }
    Ok(1)
}

/// Ruta real: usa el transporte TCP local de Ollama.
pub fn run_explain_local<W: Write, E: Write>(
    repo: &Path,
    data_dir: &Path,
    approved: bool,
    stdout: &mut W,
    stderr: &mut E,
) -> io::Result<i32> {
    run_explain(
        repo,
        data_dir,
        approved,
        &crate::ollama::tcp_transport,
        stdout,
        stderr,
    )
}
