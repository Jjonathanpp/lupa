use crate::errors::LupaError;
use crate::explanation::{explain_cached, Consent, ExplanationError, CONSENT_REQUIRED};
use crate::git::GitProvider;
use std::io::{self, Write};
use std::path::Path;

/// Mismo presupuesto que el dossier del hito 2.
const MAX_DOSSIER_CHARS: usize = 12_000;

/// Superficie de aplicación para pedir una explicación local con transporte
/// inyectado. Los tests de contrato la usan sin red ni modelo.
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

    let validated = crate::strict::validate_text_with_dossier(repo, &raw, &dossier);
    let short: String = card.fingerprint.chars().take(12).collect();
    let detail = format!("explicación validada · huella {short}");
    if let Err(error) = crate::ledger::append(&resolved, "explain", &detail) {
        return write_lupa_error(stderr, &error);
    }
    writeln!(stdout, "{validated}")?;
    Ok(0)
}

fn write_lupa_error<E: Write>(stderr: &mut E, error: &LupaError) -> io::Result<i32> {
    match error {
        // El texto del SO puede incluir rutas del repo o del disco.
        LupaError::Io(_) => writeln!(stderr, "entrada/salida no disponible")?,
        other => writeln!(stderr, "{other}")?,
    }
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

/// Ruta real: exige consentimiento y usa el transporte TCP local de FreeLLMAPI.
/// La clave se resuelve dentro del transporte, así que un acierto de caché
/// devuelve el texto sin leer `LUPA_FREELLMAPI_KEY` ni abrir conexión.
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
        &crate::llm::tcp_transport,
        stdout,
        stderr,
    )
}

#[cfg(test)]
mod tests {
    use super::write_lupa_error;
    use crate::errors::LupaError;

    #[test]
    fn io_errors_are_replaced_by_a_fixed_message() {
        let error = LupaError::Io(std::io::Error::other("C:/secreto/archivo"));
        let mut out = Vec::new();

        let code = write_lupa_error(&mut out, &error).unwrap();

        assert_eq!(code, 1);
        assert_eq!(
            String::from_utf8(out).unwrap(),
            "entrada/salida no disponible\n"
        );
    }
}
