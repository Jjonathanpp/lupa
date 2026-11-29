mod support;

use lupa::git::GitProvider;
use lupa::radar::build_card;
use support::{commit_all, env_lock, init_git, set_env, TempRepo};

#[test]
fn secret_in_readme_command_is_redacted_in_card() {
    let _lock = env_lock();
    let repo = TempRepo::new();
    init_git(&repo.path);
    repo.write(
        "Cargo.toml",
        "[package]\nname = \"tmp\"\nversion = \"0.1.0\"\n",
    );
    repo.write("README.md", "# tmp\n\ncargo run -- --api-key sk-test-123\n");
    commit_all(&repo.path, "init");

    let git = GitProvider::new(&repo.path).unwrap();
    let card = build_card(&repo.path, &git).unwrap();
    let run = card
        .facts
        .start_commands
        .iter()
        .find(|claim| claim.text.contains("cargo run"))
        .unwrap();

    assert!(!run.text.contains("sk-test-123"));
    assert!(run.text.contains("[REDACTED]"));
    assert!(run.evidence.iter().any(|e| e.path == "README.md"));
}

#[test]
fn secret_in_git_subject_and_branch_is_redacted_in_card_json() {
    let _lock = env_lock();
    let repo = TempRepo::new();
    let bin = repo.path.join("fake_git.cmd");
    let script = "@echo off\r\n\
echo %* | findstr /I /C:\"--version\" >nul\r\n\
if not errorlevel 1 ( echo git version 2.44.0 & exit /b 0 )\r\n\
echo %* | findstr /I /C:\"--git-dir\" >nul\r\n\
if not errorlevel 1 ( echo .git & exit /b 0 )\r\n\
echo %* | findstr /I /C:\"rev-parse HEAD\" >nul\r\n\
if not errorlevel 1 ( echo 0123456789abcdef0123456789abcdef01234567 & exit /b 0 )\r\n\
echo %* | findstr /I /C:\"--abbrev-ref\" >nul\r\n\
if not errorlevel 1 ( echo feature/api-key=sk-test-999 & exit /b 0 )\r\n\
echo %* | findstr /I /C:\" log \" >nul\r\n\
if not errorlevel 1 ( echo fix: password=sk-test-123 & exit /b 0 )\r\n\
echo %* | findstr /I /C:\"rev-list\" >nul\r\n\
if not errorlevel 1 ( echo 1 & exit /b 0 )\r\n\
exit /b 0\r\n";
    std::fs::write(&bin, script).unwrap();
    repo.write(
        "Cargo.toml",
        "[package]\nname = \"tmp\"\nversion = \"0.1.0\"\n",
    );

    let _git_bin = set_env("LUPA_GIT_BIN", &bin);
    let git = GitProvider::new(&repo.path).unwrap();
    let card = build_card(&repo.path, &git).unwrap();
    let json = serde_json::to_string(&card).unwrap();
    assert!(
        !json.contains("sk-test-123"),
        "subject sin redactar: {json}"
    );
    assert!(!json.contains("sk-test-999"), "branch sin redactar: {json}");
    assert!(json.contains("[REDACTED]"));
}

#[test]
fn isolated_bearer_in_git_facts_is_redacted_in_card_json() {
    let _lock = env_lock();
    let repo = TempRepo::new();
    let bin = repo.path.join("fake_git.cmd");
    let script = "@echo off\r\n\
echo %* | findstr /I /C:\"--version\" >nul\r\n\
if not errorlevel 1 ( echo git version 2.44.0 & exit /b 0 )\r\n\
echo %* | findstr /I /C:\"--git-dir\" >nul\r\n\
if not errorlevel 1 ( echo .git & exit /b 0 )\r\n\
echo %* | findstr /I /C:\"rev-parse HEAD\" >nul\r\n\
if not errorlevel 1 ( echo 0123456789abcdef0123456789abcdef01234567 & exit /b 0 )\r\n\
echo %* | findstr /I /C:\"--abbrev-ref\" >nul\r\n\
if not errorlevel 1 ( echo feature/Bearer sk-branch-777 & exit /b 0 )\r\n\
echo %* | findstr /I /C:\" log \" >nul\r\n\
if not errorlevel 1 ( echo fix: Bearer sk-subject-888 & exit /b 0 )\r\n\
echo %* | findstr /I /C:\"rev-list\" >nul\r\n\
if not errorlevel 1 ( echo 1 & exit /b 0 )\r\n\
exit /b 0\r\n";
    std::fs::write(&bin, script).unwrap();
    repo.write(
        "Cargo.toml",
        "[package]\nname = \"tmp\"\nversion = \"0.1.0\"\n",
    );

    let _git_bin = set_env("LUPA_GIT_BIN", &bin);
    let git = GitProvider::new(&repo.path).unwrap();
    let card = build_card(&repo.path, &git).unwrap();
    let json = serde_json::to_string(&card).unwrap();
    assert!(
        !json.contains("sk-branch-777"),
        "branch sin redactar: {json}"
    );
    assert!(
        !json.contains("sk-subject-888"),
        "subject sin redactar: {json}"
    );
    assert!(json.contains("[REDACTED]"));
}
