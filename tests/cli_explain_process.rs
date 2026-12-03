mod support;

use std::process::Command;
use support::TempRepo;

#[test]
fn cli_explain_without_yes_fails_with_fixed_consent_error_and_exit_1() {
    let repo = TempRepo::new();
    let data = TempRepo::new();

    let output = Command::new(env!("CARGO_BIN_EXE_lupa"))
        .args(["--repo"])
        .arg(&repo.path)
        .args(["--data-dir"])
        .arg(&data.path)
        .arg("--explain")
        .output()
        .expect("ejecutar lupa");

    let stdout = String::from_utf8(output.stdout).expect("stdout UTF-8");
    let stderr = String::from_utf8(output.stderr).expect("stderr UTF-8");

    assert_eq!(
        output.status.code(),
        Some(1),
        "stderr inesperado: {stderr:?}"
    );
    assert_eq!(stdout, "", "--explain sin --yes no debe imprimirstdout");
    assert_eq!(stderr, "consentimiento requerido\n");
}

#[test]
fn cli_explain_without_yes_reports_consent_before_resolving_data_dir() {
    let repo = TempRepo::new();

    let output = Command::new(env!("CARGO_BIN_EXE_lupa"))
        .args(["--repo"])
        .arg(&repo.path)
        .arg("--explain")
        .env_remove("LUPA_DATA_DIR")
        .env_remove("LOCALAPPDATA")
        .env_remove("XDG_DATA_HOME")
        .env_remove("HOME")
        .output()
        .expect("ejecutar lupa");

    let stdout = String::from_utf8(output.stdout).expect("stdout UTF-8");
    let stderr = String::from_utf8(output.stderr).expect("stderr UTF-8");

    assert_eq!(
        output.status.code(),
        Some(1),
        "sin --yes debe ganar el consentimiento, no la falta de data dir: {stderr:?}"
    );
    assert_eq!(stdout, "");
    assert_eq!(stderr, "consentimiento requerido\n");
}
