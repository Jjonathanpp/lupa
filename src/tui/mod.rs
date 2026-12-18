mod app;
mod events;
mod panels;
mod ui;

use crate::errors::LupaError;
use crate::git::GitProvider;
use crate::web::config::{platform_data_dir, resolve_data_dir, WebConfig};
use std::path::PathBuf;
use std::process::ExitCode;

pub use app::TuiApp;

fn fail(error: &LupaError) -> ExitCode {
    eprintln!("{error}");
    ExitCode::from(error.exit_code() as u8)
}

fn resolve_cli_data_dir(
    repo: &std::path::Path,
    override_dir: Option<PathBuf>,
) -> Result<PathBuf, LupaError> {
    let env_dir = std::env::var_os("LUPA_DATA_DIR").map(PathBuf::from);
    let platform = platform_data_dir();
    resolve_data_dir(
        repo,
        override_dir.as_deref(),
        env_dir.as_deref(),
        platform.as_deref(),
    )
}

/// Ejecuta la TUI con ratatui
pub fn run_tui(repo: PathBuf, override_dir: Option<PathBuf>) -> ExitCode {
    let git = match GitProvider::new(&repo) {
        Ok(git) => git,
        Err(error) => return fail(&error),
    };
    let data_dir = match resolve_cli_data_dir(&repo, override_dir) {
        Ok(path) => path,
        Err(error) => return fail(&error),
    };
    let config = WebConfig {
        repo: repo.clone(),
        port: 7878,
        data_dir: data_dir.clone(),
    };

    // Initialize ratatui terminal
    let mut terminal = ratatui::init();

    let mut app = TuiApp::new(repo, data_dir, config, git);
    let result = app.run(&mut terminal);

    ratatui::restore();

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Error en TUI: {e}");
            ExitCode::from(1)
        }
    }
}
