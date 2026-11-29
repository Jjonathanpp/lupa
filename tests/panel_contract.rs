use lupa::panel::{apply_key, render_startup_panel, KeyResult};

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
fn number_keys_print_unavailable_messages_and_exit_zero_without_effects() {
    let cases = [
        ('1', "Explicación con IA: disponible en el hito 2"),
        ('2', "Lista de commits: disponible en el hito 3"),
        ('3', "Comparación de ramas: disponible en el hito 3"),
    ];

    for (key, expected) in cases {
        let (stdout, result) = stdout_for(key);

        assert_eq!(
            stdout,
            format!("{expected}\n"),
            "stdout de la tecla {key:?}"
        );
        assert_eq!(result.exit_code, Some(0), "código de la tecla {key:?}");
        assert!(!result.redraw, "la tecla {key:?} no debe redibujar");
        assert!(
            result.side_effects.is_empty(),
            "la tecla {key:?} no debe lanzar IA ni tocar el repo: {:?}",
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
fn manifest_does_not_depend_on_ratatui() {
    let manifest = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
        .expect("Cargo.toml debe existir");

    assert!(
        !manifest.contains("ratatui"),
        "D-28: el panel del hito 1 no debe depender de ratatui"
    );
}
