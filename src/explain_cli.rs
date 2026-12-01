use std::io::{self, Write};
use std::path::Path;

/// Superficie de aplicación para pedir una explicación local con transporte
/// inyectado. Los tests de contrato la usan sin red y sin Ollama.
pub fn run_explain<W: Write, E: Write>(
    _repo: &Path,
    _data_dir: &Path,
    _approved: bool,
    _transport: &dyn Fn(&str, &str) -> io::Result<String>,
    _stdout: &mut W,
    _stderr: &mut E,
) -> io::Result<i32> {
    Ok(0)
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
