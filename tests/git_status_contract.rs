mod support;

use lupa::errors::LupaError;
use support::{env_lock, set_env, TempRepo};

#[test]
fn status_uses_common_flags_and_surfaces_failures() {
    let _lock = env_lock();
    let repo = TempRepo::new();
    let log = repo.path.join("args.log");
    let bin = repo.path.join("fake_git.cmd");
    let script = "@echo off\n>>\"%LUPA_FAKE_LOG%\" echo %*\nif /I \"%LUPA_FAKE_FAIL_ON%\"==\"status\" (\n  echo %* | findstr /I /C:\" status \" >nul\n  if not errorlevel 1 ( echo fatal: forced >&2 & exit /b 1 )\n)\necho %* | findstr /I /C:\"--version\" >nul\nif not errorlevel 1 ( echo git version 2.44.0 & exit /b 0 )\necho %* | findstr /I /C:\"--git-dir\" >nul\nif not errorlevel 1 ( echo .git & exit /b 0 )\necho %* | findstr /I /C:\"rev-parse HEAD\" >nul\nif not errorlevel 1 ( echo 0123456789abcdef0123456789abcdef01234567 & exit /b 0 )\necho %* | findstr /I /C:\"--abbrev-ref\" >nul\nif not errorlevel 1 ( echo main & exit /b 0 )\necho %* | findstr /I /C:\" log \" >nul\nif not errorlevel 1 ( echo init & exit /b 0 )\necho %* | findstr /I /C:\"rev-list\" >nul\nif not errorlevel 1 ( echo 1 & exit /b 0 )\nexit /b 0\n"
        .replace('\n', "\r\n");
    std::fs::write(&bin, script).unwrap();

    let _git_bin = set_env("LUPA_GIT_BIN", &bin);
    let _fake_log = set_env("LUPA_FAKE_LOG", &log);
    std::env::remove_var("LUPA_FAKE_FAIL_ON");

    let facts = lupa::git::GitProvider::new(&repo.path)
        .unwrap()
        .facts()
        .unwrap();
    assert_eq!(facts.head_full.len(), 40);

    let trace = std::fs::read_to_string(&log).unwrap();
    let status_line = trace
        .lines()
        .find(|line| line.contains("status"))
        .expect("debe invocar git status");
    for flag in [
        "--porcelain=v1",
        "-z",
        "--no-pager",
        "color.ui=false",
        "core.quotepath=false",
    ] {
        assert!(
            status_line.contains(flag),
            "falta '{flag}' en: {status_line}"
        );
    }

    std::env::set_var("LUPA_FAKE_FAIL_ON", "status");
    let failed = lupa::git::GitProvider::new(&repo.path).unwrap().facts();
    assert!(matches!(failed, Err(LupaError::GitFailed(_))));
}


#[test]
fn status_with_non_utf8_bytes_marks_repo_dirty() {
    let _lock = env_lock();
    let repo = TempRepo::new();
    let bin = repo.path.join("fake_git.cmd");
    let script = "@echo off\n\
echo %* | findstr /I /C:\"--version\" >nul\n\
if not errorlevel 1 ( echo git version 2.44.0 & exit /b 0 )\n\
echo %* | findstr /I /C:\"--git-dir\" >nul\n\
if not errorlevel 1 ( echo .git & exit /b 0 )\n\
echo %* | findstr /I /C:\" status \" >nul\n\
if not errorlevel 1 (\n\
  powershell -NoProfile -Command \"[Console]::OpenStandardOutput().Write([byte[]]@(255),0,1); [Console]::OpenStandardOutput().Flush()\"\n\
  exit /b 0\n\
)\n\
echo %* | findstr /I /C:\"rev-parse HEAD\" >nul\n\
if not errorlevel 1 ( echo 0123456789abcdef0123456789abcdef01234567 & exit /b 0 )\n\
echo %* | findstr /I /C:\"--abbrev-ref\" >nul\n\
if not errorlevel 1 ( echo main & exit /b 0 )\n\
echo %* | findstr /I /C:\" log \" >nul\n\
if not errorlevel 1 ( echo init & exit /b 0 )\n\
echo %* | findstr /I /C:\"rev-list\" >nul\n\
if not errorlevel 1 ( echo 1 & exit /b 0 )\n\
exit /b 0\n"
        .replace('\n', "\r\n");
    std::fs::write(&bin, script).unwrap();

    let _git_bin = set_env("LUPA_GIT_BIN", &bin);
    let facts = lupa::git::GitProvider::new(&repo.path)
        .unwrap()
        .facts()
        .expect("status con bytes no UTF-8 no debe abortar la ficha");
    assert!(facts.dirty);
}
