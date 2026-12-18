mod support;

use std::process::Command;

fn run(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_lupa"))
        .args(args)
        .env_remove("LUPA_DATA_DIR")
        .output()
        .expect("ejecutar lupa")
}

#[test]
fn cli_help_lists_commands_and_flags() {
    for flag in ["--help", "-h"] {
        let out = run(&[flag]);
        assert_eq!(out.status.code(), Some(0), "flag: {flag}");
        let stdout = String::from_utf8_lossy(&out.stdout);
        for needle in [
            "Uso:",
            "radar",
            "doctor",
            "commits",
            "compare",
            "diff",
            "checks",
            "review",
            "export",
            "history",
            "tui",
            "--serve",
            "--explain",
            "--data-dir",
            "--repo",
        ] {
            assert!(
                stdout.contains(needle),
                "falta {needle:?} en --help:\n{stdout}"
            );
        }
        assert!(
            out.stderr.is_empty(),
            "stderr: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

#[test]
fn cli_version_prints_name_and_version() {
    for flag in ["--version", "-V"] {
        let out = run(&[flag]);
        assert_eq!(out.status.code(), Some(0), "flag: {flag}");
        assert_eq!(
            String::from_utf8_lossy(&out.stdout).trim(),
            concat!("lupa ", env!("CARGO_PKG_VERSION"))
        );
    }
}

#[test]
fn cli_help_subcommand_and_flag_do_not_require_mandatory_refs() {
    for args in [
        vec!["help", "export"],
        vec!["export", "--help"],
        vec!["review", "-h"],
    ] {
        let out = run(&args);
        assert_eq!(out.status.code(), Some(0), "args: {args:?}");
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(stdout.contains("--from"), "args: {args:?}\n{stdout}");
        assert!(stdout.contains("--to"), "args: {args:?}\n{stdout}");
        assert!(stdout.contains("--repo"), "args: {args:?}\n{stdout}");
    }
    let out = run(&["help", "history"]);
    assert_eq!(out.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("history"), "{stdout}");
    assert!(stdout.contains("--data-dir"), "{stdout}");
}
