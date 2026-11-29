use std::io::{Result, Write};

/// Efectos que el panel nunca debe producir en el hito 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SideEffect {
    AiRequest,
    RepoWrite,
}

/// Resultado de una tecla: salida, redibujado y efectos prohibidos.
#[derive(Debug, Default)]
pub struct KeyResult {
    pub exit_code: Option<i32>,
    pub redraw: bool,
    pub side_effects: Vec<SideEffect>,
}

/// Panel por líneas: sin ratatui y sin leer el repo.
pub fn render_startup_panel(repo_label: &str) -> String {
    format!(
        "RADAR — {repo_label}\n\n[1] Explicar con IA   [2] Ver commits   [3] Comparar ramas   [q] Salir   [r] Redibujar\n"
    )
}

/// Aplica una tecla sin tocar IA ni el repo analizado.
pub fn apply_key<W: Write>(key: char, repo_label: &str, stdout: &mut W) -> Result<KeyResult> {
    let mut result = KeyResult::default();

    match key {
        '1' => {
            writeln!(stdout, "Explicación con IA: disponible en el hito 2")?;
            result.exit_code = Some(0);
        }
        '2' => {
            writeln!(stdout, "Lista de commits: disponible en el hito 3")?;
            result.exit_code = Some(0);
        }
        '3' => {
            writeln!(stdout, "Comparación de ramas: disponible en el hito 3")?;
            result.exit_code = Some(0);
        }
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
