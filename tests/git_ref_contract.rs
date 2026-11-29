mod support;

use lupa::errors::LupaError;
use support::{init_git, TempRepo};

#[test]
fn invalid_ref_errors_do_not_echo_the_reference() {
    let repo = TempRepo::new();
    init_git(&repo.path);
    let provider = lupa::git::GitProvider::new(&repo.path).unwrap();

    let invalid = provider
        .validate_ref("feature/token=abc")
        .expect_err("la ref con '=' debe ser invalida");
    let message = invalid.to_string();
    assert!(matches!(invalid, LupaError::InvalidRepo(_)));
    assert!(!message.contains("abc"), "error filtra valor: {message}");
    assert!(message.contains("ref invalida"));

    let with_newline = provider
        .validate_ref("bad\nref")
        .expect_err("la ref con salto de linea debe ser invalida");
    let message = with_newline.to_string();
    assert!(!message.contains('\n'), "error con multi-linea: {message}");
    assert!(!message.contains("bad"), "error filtra valor: {message}");
}
