use lupa::panel::{apply_key, render_startup_panel};
use std::env;
use std::io::{self, BufRead, Write};
use std::process::ExitCode;

fn repo_label() -> String {
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--repo" {
            if let Some(path) = args.next() {
                return path;
            }
        }
    }
    ".".to_string()
}

fn main() -> ExitCode {
    let repo = repo_label();
    let stdout = io::stdout();
    let mut out = stdout.lock();

    if write!(out, "{}", render_startup_panel(&repo)).is_err() {
        return ExitCode::from(1);
    }
    let _ = out.flush();

    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let Ok(line) = line else {
            return ExitCode::from(1);
        };
        let Some(key) = line.chars().next() else {
            continue;
        };
        let result = match apply_key(key, &repo, &mut out) {
            Ok(result) => result,
            Err(_) => return ExitCode::from(1),
        };
        let _ = out.flush();
        if let Some(code) = result.exit_code {
            return ExitCode::from(code as u8);
        }
    }

    ExitCode::SUCCESS
}
