use std::io::{BufRead, Result, Write};

/// Efectos que `apply_key` nunca produce por sí mismo: las acciones reales
/// las ejecuta `run_panel` a través de `PanelActions`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SideEffect {
    AiRequest,
    RepoWrite,
}

/// Opción del menú elegida con una tecla numérica.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuAction {
    Explain,
    Commits,
    Compare,
}

/// Resultado de una tecla: salida, redibujado, acción pedida y efectos.
#[derive(Debug, Default)]
pub struct KeyResult {
    pub exit_code: Option<i32>,
    pub redraw: bool,
    pub action: Option<MenuAction>,
    pub side_effects: Vec<SideEffect>,
}

/// Acciones reales del panel. `main` usa git y FreeLLMAPI; los tests usan
/// dobles sin red ni repo.
pub trait PanelActions {
    /// Solo se llama después de un «s» explícito del usuario.
    fn explain(&self, out: &mut dyn Write) -> Result<()>;
    fn commits(&self, out: &mut dyn Write) -> Result<()>;
    fn compare(&self, from: &str, to: &str, out: &mut dyn Write) -> Result<()>;
}

pub const CONSENT_PROMPT: &str = "¿Enviar el dossier redactado a FreeLLMAPI? Lo enruta a proveedores gratuitos de terceros. [s/N] ";
pub const CONSENT_DECLINED: &str = "explicación cancelada: no se envió nada";
pub const COMPARE_CANCELLED: &str = "comparación cancelada: falta la ref de origen";

/// Panel por líneas: sin ratatui y sin leer el repo.
pub fn render_startup_panel(repo_label: &str) -> String {
    format!(
        "RADAR — {repo_label}\n\n[1] Explicar con IA   [2] Ver commits   [3] Comparar ramas   [q] Salir   [r] Redibujar\n"
    )
}

/// Traduce una tecla sin tocar IA ni el repo analizado.
pub fn apply_key<W: Write>(key: char, repo_label: &str, stdout: &mut W) -> Result<KeyResult> {
    let mut result = KeyResult::default();

    match key {
        '1' => result.action = Some(MenuAction::Explain),
        '2' => result.action = Some(MenuAction::Commits),
        '3' => result.action = Some(MenuAction::Compare),
        'q' => {
            result.exit_code = Some(0);
        }
        'r' => {
            write!(stdout, "{}", render_startup_panel(repo_label))?;
            result.redraw = true;
        }
        _ => {}
    }

    Ok(result)
}

/// Bucle interactivo: lee una tecla por línea, ejecuta la acción elegida y
/// vuelve a mostrar el menú. Fin de la entrada o `q` salen con 0.
pub fn run_panel<R: BufRead, W: Write>(
    repo_label: &str,
    mut input: R,
    out: &mut W,
    actions: &dyn PanelActions,
) -> Result<i32> {
    write!(out, "{}", render_startup_panel(repo_label))?;
    out.flush()?;

    while let Some(line) = read_line(&mut input)? {
        let Some(key) = line.chars().next() else {
            continue;
        };
        let result = apply_key(key, repo_label, out)?;
        if let Some(code) = result.exit_code {
            return Ok(code);
        }
        if let Some(action) = result.action {
            run_action(action, &mut input, out, actions)?;
            writeln!(out)?;
            write!(out, "{}", render_startup_panel(repo_label))?;
        }
        out.flush()?;
    }
    Ok(0)
}

fn run_action<R: BufRead, W: Write>(
    action: MenuAction,
    input: &mut R,
    out: &mut W,
    actions: &dyn PanelActions,
) -> Result<()> {
    match action {
        MenuAction::Explain => {
            write!(out, "{CONSENT_PROMPT}")?;
            out.flush()?;
            let answer = read_line(input)?.unwrap_or_default();
            if answer.trim().eq_ignore_ascii_case("s") {
                actions.explain(out)
            } else {
                writeln!(out, "{CONSENT_DECLINED}")
            }
        }
        MenuAction::Commits => actions.commits(out),
        MenuAction::Compare => {
            write!(out, "Desde (rama o commit): ")?;
            out.flush()?;
            let from = read_line(input)?.unwrap_or_default();
            let from = from.trim();
            if from.is_empty() {
                return writeln!(out, "{COMPARE_CANCELLED}");
            }
            write!(out, "Hasta [HEAD]: ")?;
            out.flush()?;
            let to = read_line(input)?.unwrap_or_default();
            let to = match to.trim() {
                "" => "HEAD",
                other => other,
            };
            actions.compare(from, to, out)
        }
    }
}

/// Una línea sin el salto final; `None` al terminar la entrada.
fn read_line<R: BufRead>(input: &mut R) -> Result<Option<String>> {
    let mut line = String::new();
    if input.read_line(&mut line)? == 0 {
        return Ok(None);
    }
    Ok(Some(line.trim_end_matches(['\r', '\n']).to_string()))
}

#[cfg(test)]
mod tests {
    use super::{apply_key, render_startup_panel};

    #[test]
    fn render_has_one_header_and_one_menu_line() {
        let text = render_startup_panel("demo");
        assert_eq!(text.lines().count(), 3);
        assert!(text.lines().nth(2).unwrap().contains("[q] Salir"));
    }

    #[test]
    fn apply_key_never_reports_side_effects() {
        for key in ['1', '2', '3', 'q', 'r', 'x'] {
            let mut out = Vec::new();
            let result = apply_key(key, "demo", &mut out).unwrap();
            assert!(result.side_effects.is_empty());
        }
    }
}
