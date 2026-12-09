mod support;

use lupa::strict::{validate_text, validate_text_with_dossier};
use support::TempRepo;

fn repo_with_readme() -> TempRepo {
    let repo = TempRepo::new();
    repo.write("README.md", "# demo\n");
    repo
}

#[test]
fn strict_text_keeps_supported_citation_and_turns_invented_line_to_unknown() {
    let repo = repo_with_readme();
    let input = "El proyecto es demo [README.md:1]\nUsa Kubernetes [README.md:1]";

    let output = validate_text(&repo.path, input);

    assert_eq!(output, "El proyecto es demo [README.md:1]\nno lo sé");
}

#[test]
fn strict_text_without_citation_returns_unknown() {
    let repo = repo_with_readme();

    let output = validate_text(&repo.path, "Afirmación inventada");

    assert_eq!(output, "no lo sé");
}

#[test]
fn strict_text_rejects_unsafe_citation() {
    let repo = repo_with_readme();

    let output = validate_text(&repo.path, "Cita mala [../secreto.txt:1]");

    assert_eq!(output, "no lo sé");
}

#[test]
fn strict_text_rejects_invented_citation_inside_the_body() {
    let repo = repo_with_readme();

    let output = validate_text(&repo.path, "Usa [../secreto.txt:1] y demo [README.md:1]");

    assert_eq!(
        output, "no lo sé",
        "una cita válida al final no puede blanquear otra insegura en el cuerpo"
    );
}

#[test]
fn strict_text_accepts_citation_followed_by_a_period() {
    let repo = repo_with_readme();

    let output = validate_text(&repo.path, "El proyecto es demo [README.md:1].");

    assert_eq!(output, "El proyecto es demo [README.md:1]");
}

#[test]
fn strict_text_turns_empty_model_output_into_unknown() {
    let repo = repo_with_readme();

    assert_eq!(validate_text(&repo.path, ""), "no lo sé");
    assert_eq!(validate_text(&repo.path, "  \n\t\n"), "no lo sé");
}

#[test]
fn strict_text_rejects_claims_supported_only_by_stopwords() {
    let repo = TempRepo::new();
    repo.write("README.md", "para este todo desde cuando\n");

    let output = validate_text(&repo.path, "para este todo inventado [README.md:1]");

    assert_eq!(output, "no lo sé");
}

#[test]
fn strict_text_redacts_secret_like_citation_path() {
    let repo = TempRepo::new();
    repo.write("token=abc.txt", "demo\n");

    let output = validate_text(&repo.path, "El proyecto es demo [token=abc.txt:1]");

    assert_eq!(output, "El proyecto es demo [token=[REDACTED]]");
}

fn rust_repo() -> TempRepo {
    let repo = TempRepo::new();
    repo.write("Cargo.toml", "[package]\nname = \"demo\"\n");
    repo.write("src/main.rs", "use demo::run;\n");
    repo
}

const DOSSIER: &str = "lenguaje: Rust [Cargo.toml:2]\nentrada: src/main.rs [src/main.rs:1]\n";

#[test]
fn strict_text_keeps_claim_backed_by_dossier_fact_with_same_citation() {
    let repo = rust_repo();
    let input = "El lenguaje es Rust [Cargo.toml:2]\nLa entrada es src/main.rs [src/main.rs:1]";

    let output = validate_text_with_dossier(&repo.path, input, DOSSIER);

    assert_eq!(
        output, input,
        "un hecho que lupa extrajo respalda su propia cita"
    );
}

#[test]
fn strict_text_rejects_claim_sharing_only_the_dossier_label() {
    let repo = rust_repo();

    let output =
        validate_text_with_dossier(&repo.path, "El lenguaje es Python [Cargo.toml:2]", DOSSIER);

    assert_eq!(
        output, "no lo sé",
        "la etiqueta del dossier no prueba el contenido"
    );
}

#[test]
fn strict_text_rejects_dossier_fact_used_with_another_citation() {
    let repo = rust_repo();

    let output =
        validate_text_with_dossier(&repo.path, "El lenguaje es Rust [src/main.rs:1]", DOSSIER);

    assert_eq!(
        output, "no lo sé",
        "el hecho solo respalda la cita con la que vino"
    );
}

#[test]
fn strict_text_with_dossier_still_rejects_unsafe_citation() {
    let repo = rust_repo();
    let dossier = "lenguaje: Rust [../secreto.txt:1]\n";

    let output = validate_text_with_dossier(
        &repo.path,
        "El lenguaje es Rust [../secreto.txt:1]",
        dossier,
    );

    assert_eq!(output, "no lo sé");
}
