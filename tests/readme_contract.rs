//! S-019: el README debe mostrar una demo real y enlazar la evidencia TDD.
//! El test falla si vuelve a describir subcomandos ya implementados como
//! pendientes o si la evidencia de los hitos 3 a 6 desaparece.

fn evidence() -> String {
    std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/tdd-evidence.md"))
        .expect("leer docs/tdd-evidence.md")
}

#[test]
fn readme_demo_documents_tdd_evidence() {
    let readme = include_str!("../README.md");

    assert!(readme.contains("## Demo"), "falta la seccion Demo");
    for command in [
        "lupa commits --repo",
        "lupa compare --repo",
        "lupa diff --repo",
        "lupa checks --repo",
        "lupa review --repo",
    ] {
        assert!(
            readme.contains(command),
            "falta la demo del comando: {command}"
        );
    }
    assert!(
        readme.contains("docs/tdd-evidence.md"),
        "el README debe enlazar la evidencia TDD"
    );
    assert!(
        !readme.contains("sigue sin implementarse"),
        "el README no puede describir como pendiente un subcomando ya implementado"
    );

    let evidence = evidence();
    for marker in ["Hito 3", "Hito 4", "Hito 5", "Hito 6"] {
        assert!(evidence.contains(marker), "falta {marker} en la evidencia");
    }
    for story in ["S-015", "S-016", "S-017", "S-018"] {
        assert!(evidence.contains(story), "falta la evidencia de {story}");
    }
}
