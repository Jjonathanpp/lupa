mod support;

use lupa::explain_cli::run_explain;
use std::process::Command;
use support::{commit_all, init_git, TempRepo};

fn seed_repo() -> TempRepo {
    let repo = TempRepo::new();
    init_git(&repo.path);
    repo.write(
        "Cargo.toml",
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n",
    );
    repo.write("README.md", "# demo\n");
    commit_all(&repo.path, "init");
    repo
}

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

#[test]
fn cli_explain_with_yes_without_api_key_prints_fixed_error_and_exit_1() {
    // Repo válido: el flujo llega al transporte, que es donde se exige la clave.
    let repo = seed_repo();
    let data = TempRepo::new();

    let output = Command::new(env!("CARGO_BIN_EXE_lupa"))
        .args(["--repo"])
        .arg(&repo.path)
        .args(["--data-dir"])
        .arg(&data.path)
        .args(["--explain", "--yes"])
        .env_remove("LUPA_FREELLMAPI_KEY")
        .output()
        .expect("ejecutar lupa");

    let stdout = String::from_utf8(output.stdout).expect("stdout UTF-8");
    let stderr = String::from_utf8(output.stderr).expect("stderr UTF-8");

    assert_eq!(
        output.status.code(),
        Some(1),
        "stderr inesperado: {stderr:?}"
    );
    assert_eq!(stdout, "");
    assert_eq!(
        stderr,
        "falta la API key de FreeLLMAPI (LUPA_FREELLMAPI_KEY)\n"
    );
}

#[test]
fn cli_explain_reuses_cache_without_api_key() {
    let repo = seed_repo();
    let data = TempRepo::new();
    let transport = |_: &str, _: &str| {
        Ok(r#"{"choices":[{"message":{"role":"assistant","content":"El proyecto es demo [README.md:1]"}}]}"#
            .to_string())
    };
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();

    let seeded = run_explain(
        &repo.path,
        &data.path,
        true,
        &transport,
        &mut stdout,
        &mut stderr,
    )
    .expect("sembrar la caché no debe fallar");
    assert_eq!(seeded, 0);
    assert_eq!(
        String::from_utf8(stdout).unwrap(),
        "El proyecto es demo [README.md:1]\n"
    );

    let output = Command::new(env!("CARGO_BIN_EXE_lupa"))
        .args(["--repo"])
        .arg(&repo.path)
        .args(["--data-dir"])
        .arg(&data.path)
        .args(["--explain", "--yes"])
        .env_remove("LUPA_FREELLMAPI_KEY")
        .output()
        .expect("ejecutar lupa");

    assert_eq!(
        output.status.code(),
        Some(0),
        "un acierto de caché no debe exigir clave: {:?}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8(output.stdout).expect("stdout UTF-8"),
        "El proyecto es demo [README.md:1]\n"
    );
    assert_eq!(String::from_utf8(output.stderr).expect("stderr UTF-8"), "");
}
