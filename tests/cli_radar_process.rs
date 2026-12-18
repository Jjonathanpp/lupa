mod support;

use std::process::Command;
use support::{commit_all, init_git, TempRepo};

fn rust_repo() -> TempRepo {
    let repo = TempRepo::new();
    init_git(&repo.path);
    repo.write(
        "Cargo.toml",
        "[package]\nname = \"demo\"\nlicense = \"MIT\"\n",
    );
    repo.write("src/main.rs", "fn main() {}\n");
    repo.write("README.md", "# demo\n\n```\ncargo run\n```\n");
    commit_all(&repo.path, "first");
    repo
}

#[test]
fn cli_radar_prints_the_card_with_citations_and_exits() {
    let repo = rust_repo();
    let data = TempRepo::new();
    let out = Command::new(env!("CARGO_BIN_EXE_lupa"))
        .args(["radar", "--repo"])
        .arg(&repo.path)
        .arg("--data-dir")
        .arg(&data.path)
        .output()
        .expect("run lupa");
    let stdout = String::from_utf8(out.stdout).unwrap();
    let stderr = String::from_utf8(out.stderr).unwrap();

    assert_eq!(out.status.code(), Some(0), "stderr: {stderr}");
    assert!(stdout.starts_with("▓▓▓ RADAR — "), "{stdout}");
    assert!(stdout.contains("lenguaje  Rust"), "{stdout}");
    assert!(stdout.contains("Cargo.toml:"), "{stdout}");
    assert!(stdout.contains("ARRANQUE"), "{stdout}");
    assert!(stdout.contains("RIESGOS"), "{stdout}");
    assert!(
        !stdout.contains('\u{1b}'),
        "sin colores si stdout no es terminal"
    );
}

#[test]
fn cli_doctor_reports_git_ok_for_a_valid_repo() {
    let repo = rust_repo();
    let out = Command::new(env!("CARGO_BIN_EXE_lupa"))
        .args(["doctor", "--repo"])
        .arg(&repo.path)
        .env_remove("LUPA_FREELLMAPI_KEY")
        .output()
        .expect("run lupa");
    let stdout = String::from_utf8(out.stdout).unwrap();

    assert!(stdout.contains("[ok] git"), "{stdout}");
    assert!(stdout.contains("[falta] LUPA_FREELLMAPI_KEY"), "{stdout}");
    assert_eq!(out.status.code(), Some(1), "falta la clave: {stdout}");
}
