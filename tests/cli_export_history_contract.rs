mod support;

use lupa::explain_cli::run_explain;
use lupa::ledger;
use std::process::Command;
use support::{commit_all, git, init_git, TempRepo};

fn seed_range_repo() -> TempRepo {
    let repo = TempRepo::new();
    init_git(&repo.path);
    repo.write(
        "Cargo.toml",
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n",
    );
    repo.write("src/app.rs", "fn main() {}\n");
    commit_all(&repo.path, "primer cambio");
    git(&repo.path, &["tag", "base"]);
    repo.write("src/app.rs", "fn main() {}\n// TODO: completar\n");
    commit_all(&repo.path, "feat: segundo cambio");
    repo
}

fn run_lupa(args: &[&str], repo: &TempRepo, data: &TempRepo) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_lupa"))
        .args(args)
        .arg("--repo")
        .arg(&repo.path)
        .arg("--data-dir")
        .arg(&data.path)
        .env_remove("LUPA_DATA_DIR")
        .output()
        .expect("ejecutar lupa")
}

#[test]
fn cli_export_prints_pr_markdown_and_records_ledger_entry() {
    let repo = seed_range_repo();
    let data = TempRepo::new();

    let out = run_lupa(&["export", "--from", "base", "--to", "HEAD"], &repo, &data);
    let stdout = String::from_utf8(out.stdout).expect("stdout UTF-8");
    let stderr = String::from_utf8(out.stderr).expect("stderr UTF-8");

    assert_eq!(out.status.code(), Some(0), "stderr: {stderr}");
    for expected in [
        "## Resumen",
        "## Commits",
        "## Archivos",
        "## Hallazgos",
        "feat: segundo cambio",
        "src/app.rs",
        "TODO",
        "base..HEAD",
    ] {
        assert!(stdout.contains(expected), "falta {expected:?}:\n{stdout}");
    }
    assert!(
        !stdout.contains("tdd@example.com"),
        "no debe publicar el email:\n{stdout}"
    );

    let entries = ledger::read(&data.path).unwrap();
    assert_eq!(entries.len(), 1, "entries: {entries:?}");
    assert_eq!(entries[0].action, "export");
    assert!(
        entries[0].detail.contains("base..HEAD"),
        "detalle inesperado: {}",
        entries[0].detail
    );
}

#[test]
fn cli_export_rejects_invalid_ref_without_recording_ledger() {
    let repo = seed_range_repo();
    let data = TempRepo::new();

    let out = run_lupa(
        &["export", "--from", "no-existe", "--to", "HEAD"],
        &repo,
        &data,
    );
    let stdout = String::from_utf8(out.stdout).expect("stdout UTF-8");
    let stderr = String::from_utf8(out.stderr).expect("stderr UTF-8");

    assert_eq!(out.status.code(), Some(2), "stderr: {stderr}");
    assert_eq!(stdout, "");
    assert!(stderr.contains("repo inválido"), "{stderr}");
    assert!(ledger::read(&data.path).unwrap().is_empty());
    assert!(
        !data.path.join(ledger::FILE_NAME).exists(),
        "no debe crear el ledger si la ref falla"
    );
}

#[test]
fn cli_history_lists_newest_first_and_handles_empty_ledger() {
    let repo = seed_range_repo();
    let data = TempRepo::new();

    let empty = run_lupa(&["history"], &repo, &data);
    assert_eq!(empty.status.code(), Some(0));
    assert_eq!(
        String::from_utf8(empty.stdout).unwrap(),
        "sin actividad todavía\n"
    );
    assert!(
        !data.path.join(ledger::FILE_NAME).exists(),
        "leer el historial vacío no debe crear el archivo"
    );

    ledger::append(&data.path, "export", "resumen PR base..HEAD").unwrap();
    ledger::append(&data.path, "explain", "explicación validada").unwrap();

    let listed = run_lupa(&["history"], &repo, &data);
    let stdout = String::from_utf8(listed.stdout).expect("stdout UTF-8");
    assert_eq!(listed.status.code(), Some(0));
    let explain_at = stdout
        .find("[explain] explicación validada")
        .expect("falta explain");
    let export_at = stdout
        .find("[export] resumen PR base..HEAD")
        .expect("falta export");
    assert!(
        explain_at < export_at,
        "el historial debe mostrar lo más reciente primero:\n{stdout}"
    );
}

#[test]
fn cli_explain_records_ledger_entry_without_sending_email_or_paths() {
    let repo = seed_range_repo();
    let data = TempRepo::new();
    let transport = |_: &str, _: &str| {
        Ok(r#"{"choices":[{"message":{"role":"assistant","content":"El proyecto es demo [Cargo.toml:2]"}}]}"#.to_string())
    };
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();

    let code = run_explain(
        &repo.path,
        &data.path,
        true,
        &transport,
        &mut stdout,
        &mut stderr,
    )
    .expect("escribir salida no debe fallar");

    assert_eq!(code, 0, "stderr: {}", String::from_utf8_lossy(&stderr));
    let entries = ledger::read(&data.path).unwrap();
    assert_eq!(entries.len(), 1, "entries: {entries:?}");
    assert_eq!(entries[0].action, "explain");
    assert!(
        entries[0].detail.contains("explicación validada"),
        "detalle inesperado: {}",
        entries[0].detail
    );
    assert!(!entries[0].detail.contains("tdd@example.com"));
}
