mod support;

use lupa::strict::validate_text;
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
