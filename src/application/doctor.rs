use crate::git::GitProvider;
use std::io::{Result, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::Path;
use std::time::Duration;

/// Comprobaciones del entorno. `main` usa las reales; los tests, dobles.
pub trait DoctorProbes {
    /// Git resuelto y repo válido; el error es un texto fijo de `LupaError`.
    fn git(&self) -> std::result::Result<(), String>;
    /// Algo escucha en el endpoint fijo de FreeLLMAPI (solo loopback).
    fn freellmapi_reachable(&self) -> bool;
    /// La clave existe en el entorno. Nunca se imprime su valor.
    fn api_key_present(&self) -> bool;
}

/// Imprime una línea `[ok]` o `[falta]` por comprobación, con la forma de
/// arreglarla. Sale con 0 solo si todo está listo.
pub fn run_doctor<W: Write>(probes: &dyn DoctorProbes, out: &mut W) -> Result<i32> {
    let mut all_ok = true;

    match probes.git() {
        Ok(()) => writeln!(out, "[ok] git y repo válidos")?,
        Err(reason) => {
            all_ok = false;
            writeln!(out, "[falta] git: {}", reason.trim_end())?;
        }
    }

    if probes.freellmapi_reachable() {
        writeln!(out, "[ok] FreeLLMAPI responde en {}", crate::llm::ENDPOINT)?;
    } else {
        all_ok = false;
        writeln!(
            out,
            "[falta] FreeLLMAPI no responde en {}: abrí la app FreeLLMAPI",
            crate::llm::ENDPOINT
        )?;
    }

    if probes.api_key_present() {
        writeln!(out, "[ok] {} configurada", crate::llm::API_KEY_ENV)?;
    } else {
        all_ok = false;
        writeln!(
            out,
            "[falta] {key} sin configurar: copiá la unified key de FreeLLMAPI y corré setx {key} \"<key>\" en una terminal nueva",
            key = crate::llm::API_KEY_ENV
        )?;
    }

    Ok(if all_ok { 0 } else { 1 })
}

/// Comprobaciones reales: git local, conexión TCP a loopback y entorno.
pub struct RealProbes<'a> {
    pub repo: &'a Path,
}

impl DoctorProbes for RealProbes<'_> {
    fn git(&self) -> std::result::Result<(), String> {
        GitProvider::new(self.repo)
            .and_then(|git| git.facts())
            .map(|_| ())
            .map_err(|error| error.to_string())
    }

    fn freellmapi_reachable(&self) -> bool {
        let address = SocketAddr::from(([127, 0, 0, 1], 31415));
        TcpStream::connect_timeout(&address, Duration::from_secs(1)).is_ok()
    }

    fn api_key_present(&self) -> bool {
        crate::llm::api_key_from_env().is_ok()
    }
}
