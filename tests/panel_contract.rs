use lupa::panel::{
    apply_key, render_startup_panel, run_panel, KeyResult, MenuAction, PanelActions,
};
use std::cell::RefCell;
use std::io::{self, Write};

const REPO: &str = "C:/Users/jonat/Documents/rust/lupa-demo";

fn stdout_for(key: char) -> (String, KeyResult) {
    let mut stdout = Vec::new();
    let result = apply_key(key, REPO, &mut stdout).expect("escribir en stdout no debe fallar");
    let text = String::from_utf8(stdout).expect("stdout debe ser UTF-8");
    (text, result)
}

#[test]
fn startup_panel_shows_radar_and_unavailable_menu_message() {
    let panel = render_startup_panel(REPO);
    let lines: Vec<&str> = panel.lines().collect();

    assert_eq!(
        lines.first().copied(),
        Some("RADAR — C:/Users/jonat/Documents/rust/lupa-demo")
    );

    let menu = lines
        .iter()
        .find(|line| line.contains("[1]"))
        .expect("debe existir la línea de menú");

    for key in ["[1]", "[2]", "[3]", "[q]", "[r]"] {
        assert!(menu.contains(key), "falta {key} en el menú: {menu:?}");
    }

    for label in [
        "Explicar con IA",
        "Ver commits",
        "Comparar ramas",
        "Salir",
        "Redibujar",
    ] {
        assert!(
            menu.contains(label),
            "falta etiqueta {label:?} en el menú: {menu:?}"
        );
    }
}

#[test]
fn number_keys_request_menu_actions_without_exiting_or_side_effects() {
    let cases = [
        ('1', MenuAction::Explain),
        ('2', MenuAction::Commits),
        ('3', MenuAction::Compare),
    ];

    for (key, expected) in cases {
        let (stdout, result) = stdout_for(key);

        assert_eq!(
            stdout, "",
            "la tecla {key:?} no escribe: la acción la hace el bucle"
        );
        assert_eq!(result.action, Some(expected), "acción de la tecla {key:?}");
        assert_eq!(result.exit_code, None, "la tecla {key:?} vuelve al menú");
        assert!(
            result.side_effects.is_empty(),
            "apply_key no lanza IA ni toca el repo: {:?}",
            result.side_effects
        );
    }
}

#[test]
fn quit_exits_zero_and_redraw_repaints_the_panel() {
    let (stdout, result) = stdout_for('q');

    assert_eq!(stdout, "", "[q] no debe escribir mensaje");
    assert_eq!(result.exit_code, Some(0));
    assert!(!result.redraw);
    assert!(result.side_effects.is_empty());

    let (stdout, result) = stdout_for('r');
    let panel = render_startup_panel(REPO);

    assert_eq!(stdout, panel, "[r] debe redibujar la ficha");
    assert_eq!(result.exit_code, None, "[r] sigue esperando tecla");
    assert!(result.redraw, "[r] debe marcar redibujado");
    assert!(result.side_effects.is_empty());
}

#[test]
fn unknown_keys_are_ignored() {
    for key in ['x', ' ', '\n', '→'] {
        let (stdout, result) = stdout_for(key);

        assert_eq!(stdout, "", "tecla {key:?} no debe escribir");
        assert_eq!(result.exit_code, None, "tecla {key:?} no debe salir");
        assert!(!result.redraw, "tecla {key:?} no debe redibujar");
        assert!(result.side_effects.is_empty());
    }
}

#[test]
fn panel_module_does_not_depend_on_ratatui() {
    let panel_source = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/interfaces/panel.rs"
    ))
    .expect("src/panel.rs debe existir");

    assert!(
        !panel_source.contains("ratatui"),
        "D-28: el panel del hito 1 no debe depender de ratatui"
    );
}

#[derive(Default)]
struct FakeActions {
    calls: RefCell<Vec<String>>,
}

impl PanelActions for FakeActions {
    fn explain(&self, out: &mut dyn Write) -> io::Result<()> {
        self.calls.borrow_mut().push("explain".into());
        writeln!(out, "EXPLICACION")
    }
    fn commits(&self, out: &mut dyn Write) -> io::Result<()> {
        self.calls.borrow_mut().push("commits".into());
        writeln!(out, "abc123 primer commit")
    }
    fn compare(&self, from: &str, to: &str, out: &mut dyn Write) -> io::Result<()> {
        self.calls
            .borrow_mut()
            .push(format!("compare {from}..{to}"));
        writeln!(out, "src/main.rs")
    }
}

fn run_script(script: &str) -> (i32, String, Vec<String>) {
    let actions = FakeActions::default();
    let mut out = Vec::new();
    let code = run_panel(REPO, script.as_bytes(), &mut out, &actions).unwrap();
    let calls = actions.calls.borrow().clone();
    (code, String::from_utf8(out).unwrap(), calls)
}

#[test]
fn explain_runs_only_after_explicit_consent() {
    let (code, out, calls) = run_script(concat!("1\n", "n\n", "q\n"));
    assert_eq!(code, 0);
    assert!(calls.is_empty(), "sin «s» no se envía nada: {calls:?}");
    assert!(out.contains("[s/N]"), "debe pedir consentimiento: {out}");
    assert!(out.contains("no se envió nada"), "{out}");

    let (_, out, calls) = run_script(concat!("1\n", "s\n", "q\n"));
    assert_eq!(calls, vec!["explain"]);
    assert!(out.contains("EXPLICACION"), "{out}");
}

#[test]
fn commits_and_compare_run_and_return_to_menu() {
    // [2]; [3] main→feature; [3] main→(vacío = HEAD); [q]
    let (code, out, calls) = run_script(concat!(
        "2\n",
        "3\n",
        "main\n",
        "feature\n",
        "3\n",
        "main\n",
        "\n",
        "q\n"
    ));

    assert_eq!(code, 0);
    assert_eq!(
        calls,
        vec!["commits", "compare main..feature", "compare main..HEAD"]
    );
    assert!(out.contains("abc123 primer commit"), "{out}");
    assert!(
        out.matches("[1] Explicar con IA").count() >= 4,
        "el menú se vuelve a mostrar tras cada acción: {out}"
    );
}

#[test]
fn compare_without_base_ref_does_nothing() {
    let (_, out, calls) = run_script(concat!("3\n", "\n", "q\n"));
    assert!(calls.is_empty(), "{calls:?}");
    assert!(out.contains("comparación cancelada"), "{out}");
}

#[test]
fn end_of_input_exits_zero() {
    let (code, _, calls) = run_script("2\n");
    assert_eq!(code, 0);
    assert_eq!(calls, vec!["commits"]);
}
