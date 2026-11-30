use lupa::errors::LupaError;
use lupa::git::GitProvider;
use lupa::panel::{apply_key, render_startup_panel};
use lupa::web::cli::parse_args;
use lupa::web::config::{platform_data_dir, resolve_data_dir, WebConfig};
use lupa::web::server::serve;
use std::env;
use std::io::{self, BufRead, Write};
use std::path::PathBuf;
use std::process::ExitCode;

fn fail(error: &LupaError) -> ExitCode {
    eprintln!("{error}");
    ExitCode::from(error.exit_code() as u8)
}

fn run_web(repo: PathBuf, port: u16, override_dir: Option<PathBuf>) -> ExitCode {
    let git = match GitProvider::new(&repo) {
        Ok(git) => git,
        Err(error) => return fail(&error),
    };
    let env_dir = env::var_os("LUPA_DATA_DIR").map(PathBuf::from);
    let platform = platform_data_dir();
    let data_dir = match resolve_data_dir(
        &repo,
        override_dir.as_deref(),
        env_dir.as_deref(),
        platform.as_deref(),
    ) {
        Ok(path) => path,
        Err(error) => return fail(&error),
    };
    let config = WebConfig {
        repo,
        port,
        data_dir,
    };
    match serve(&config, &git) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => fail(&error),
    }
}

fn main() -> ExitCode {
    let args = match parse_args() {
        Ok(args) => args,
        Err(error) => return fail(&error),
    };
    if args.serve {
        return run_web(args.repo, args.port, args.data_dir);
    }

    let repo = args.repo.to_string_lossy().into_owned();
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
