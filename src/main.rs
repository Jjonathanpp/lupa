use lupa::checks;
use lupa::errors::LupaError;
use lupa::explain_cli::run_explain_local;
use lupa::explanation::{Consent, CONSENT_REQUIRED};
use lupa::git::GitProvider;
use lupa::llm;
use lupa::panel::{run_panel, PanelActions};
use lupa::review::{
    build_dossier, review_diff, AiReview, AI_SKIPPED, AI_UNAVAILABLE, MAX_DOSSIER_CHARS,
};
use lupa::web::cli::{parse_args, Command};
use lupa::web::config::{platform_data_dir, resolve_data_dir, WebConfig};
use lupa::web::server::serve;
use std::env;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;

fn fail(error: &LupaError) -> ExitCode {
    eprintln!("{error}");
    ExitCode::from(error.exit_code() as u8)
}

/// Misma prioridad que la web: override, LUPA_DATA_DIR, plataforma. Si no
/// hay ninguno, falla cerrado sin inventar una ruta dentro del repo.
fn run_cli_explain(repo: PathBuf, explicit: Option<PathBuf>, approved: bool) -> ExitCode {
    // El consentimiento gana a cualquier configuración: sin `--yes` no se
    // resuelve el data dir, no se lee la caché y no se abre la red.
    if !approved {
        eprint!("{CONSENT_REQUIRED}");
        return ExitCode::from(1);
    }
    let env_dir = env::var_os("LUPA_DATA_DIR").map(PathBuf::from);
    let platform = platform_data_dir();
    let Some(data_dir) = explicit.or(env_dir).or(platform) else {
        return fail(&LupaError::InvalidConfig(
            "sin directorio de datos".to_string(),
        ));
    };
    let stdout = io::stdout();
    let mut out = stdout.lock();
    let stderr = io::stderr();
    let mut err = stderr.lock();
    match run_explain_local(&repo, &data_dir, approved, &mut out, &mut err) {
        Ok(code) => ExitCode::from(code as u8),
        Err(_) => ExitCode::from(1),
    }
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

/// Imprime la ficha del Radar en texto (mismas líneas citadas que el
/// dossier, ya redactadas) y sale. Usa la misma caché que la web.
fn run_radar(repo: PathBuf, override_dir: Option<PathBuf>) -> ExitCode {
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
    let card = match lupa::cache::load_or_build(&repo, &git, &data_dir, || {
        lupa::radar::build_card(&repo, &git)
    }) {
        Ok(card) => card,
        Err(error) => return fail(&error),
    };
    let text = lupa::dossier::build(&card, usize::MAX);
    let stdout = io::stdout();
    let mut out = stdout.lock();
    if write!(
        out,
        "RADAR — {}

{text}",
        repo.display()
    )
    .is_err()
    {
        return ExitCode::from(1);
    }
    ExitCode::SUCCESS
}

fn run_doctor_cli(repo: PathBuf) -> ExitCode {
    let stdout = io::stdout();
    let mut out = stdout.lock();
    match lupa::doctor::run_doctor(&lupa::doctor::RealProbes { repo: &repo }, &mut out) {
        Ok(code) => ExitCode::from(code as u8),
        Err(_) => ExitCode::from(1),
    }
}

fn run_commits(repo: PathBuf) -> ExitCode {
    let git = match GitProvider::new(&repo) {
        Ok(git) => git,
        Err(error) => return fail(&error),
    };
    let commits = match git.list_commits() {
        Ok(commits) => commits,
        Err(error) => return fail(&error),
    };
    let stdout = io::stdout();
    let mut out = stdout.lock();
    for commit in commits {
        if writeln!(out, "{} {}", commit.short_hash, commit.subject).is_err() {
            return ExitCode::from(1);
        }
    }
    ExitCode::SUCCESS
}

fn run_compare(repo: PathBuf, from: &str, to: &str) -> ExitCode {
    let git = match GitProvider::new(&repo) {
        Ok(git) => git,
        Err(error) => return fail(&error),
    };
    let files = match git.compare_refs(from, to) {
        Ok(files) => files,
        Err(error) => return fail(&error),
    };
    let stdout = io::stdout();
    let mut out = stdout.lock();
    for file in files {
        if writeln!(out, "{file}").is_err() {
            return ExitCode::from(1);
        }
    }
    ExitCode::SUCCESS
}

fn run_checks(repo: PathBuf, from: &str, to: &str) -> ExitCode {
    let git = match GitProvider::new(&repo) {
        Ok(git) => git,
        Err(error) => return fail(&error),
    };
    let diff = match git.diff_unified(from, to) {
        Ok(diff) => diff,
        Err(error) => return fail(&error),
    };
    let findings = match checks::check_diff(&repo, &diff) {
        Ok(findings) => findings,
        Err(error) => return fail(&error),
    };
    let stdout = io::stdout();
    let mut out = stdout.lock();
    if findings.is_empty() {
        if writeln!(out, "sin hallazgos deterministas").is_err() {
            return ExitCode::from(1);
        }
        return ExitCode::SUCCESS;
    }
    for finding in findings {
        let line = finding.line.map(|n| n.to_string()).unwrap_or_default();
        if writeln!(out, "{}\t{}\t{}", finding.message, finding.path, line).is_err() {
            return ExitCode::from(1);
        }
    }
    ExitCode::SUCCESS
}

/// Review combinado: los hallazgos deterministas siempre salen; la IA solo
/// cuando se pidio consentimiento mediante '--yes'. Sin modelo no falla: avisa.
fn run_review(repo: PathBuf, from: &str, to: &str, consent_requested: bool) -> ExitCode {
    let git = match GitProvider::new(&repo) {
        Ok(git) => git,
        Err(error) => return fail(&error),
    };
    let diff = match git.diff_unified(from, to) {
        Ok(diff) => diff,
        Err(error) => return fail(&error),
    };
    let dossier = build_dossier(&diff, MAX_DOSSIER_CHARS);
    let consent = consent_requested.then(|| Consent::for_dossier(&dossier));
    let review = match review_diff(&repo, &diff, &dossier, consent, &llm::tcp_transport) {
        Ok(review) => review,
        Err(error) => return fail(&error),
    };
    let stdout = io::stdout();
    let mut out = stdout.lock();
    for finding in &review.findings {
        let line = finding.line.map(|n| n.to_string()).unwrap_or_default();
        if writeln!(out, "{}\t{}\t{}", finding.message, finding.path, line).is_err() {
            return ExitCode::from(1);
        }
    }
    if review.findings.is_empty() && writeln!(out, "sin hallazgos deterministas").is_err() {
        return ExitCode::from(1);
    }
    let text = match &review.ai {
        AiReview::Validated(text) => text.as_str(),
        AiReview::Unavailable => AI_UNAVAILABLE,
        AiReview::Skipped => AI_SKIPPED,
    };
    if writeln!(out, "IA: {text}").is_err() {
        return ExitCode::from(1);
    }
    ExitCode::SUCCESS
}

fn run_diff(repo: PathBuf, from: &str, to: &str) -> ExitCode {
    let git = match GitProvider::new(&repo) {
        Ok(git) => git,
        Err(error) => return fail(&error),
    };
    let diff = match git.diff_unified(from, to) {
        Ok(diff) => diff,
        Err(error) => return fail(&error),
    };
    let stdout = io::stdout();
    let mut out = stdout.lock();
    if write!(out, "{}", diff.render()).is_err() {
        return ExitCode::from(1);
    }
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let args = match parse_args() {
        Ok(args) => args,
        Err(error) => return fail(&error),
    };
    match args.command {
        Some(Command::Radar) => return run_radar(args.repo, args.data_dir),
        Some(Command::Doctor) => return run_doctor_cli(args.repo),
        Some(Command::Commits) => return run_commits(args.repo),
        Some(Command::Compare { from, to }) => return run_compare(args.repo, &from, &to),
        Some(Command::Diff { from, to }) => return run_diff(args.repo, &from, &to),
        Some(Command::Checks { from, to }) => return run_checks(args.repo, &from, &to),
        Some(Command::Review { from, to }) => return run_review(args.repo, &from, &to, args.yes),
        None => {}
    }
    if args.explain {
        return run_cli_explain(args.repo, args.data_dir, args.yes);
    }
    if args.serve {
        return run_web(args.repo, args.port, args.data_dir);
    }

    let label = args.repo.to_string_lossy().into_owned();
    let actions = RealPanelActions {
        repo: args.repo,
        data_dir: args.data_dir,
    };
    let stdout = io::stdout();
    let mut out = stdout.lock();
    let stdin = io::stdin();
    match run_panel(&label, stdin.lock(), &mut out, &actions) {
        Ok(code) => ExitCode::from(code as u8),
        Err(_) => ExitCode::from(1),
    }
}

/// Acciones reales del panel: git local y FreeLLMAPI. Los errores se
/// muestran en el panel y se vuelve al menú en vez de cerrar el programa.
struct RealPanelActions {
    repo: PathBuf,
    data_dir: Option<PathBuf>,
}

impl PanelActions for RealPanelActions {
    fn explain(&self, out: &mut dyn Write) -> io::Result<()> {
        let env_dir = env::var_os("LUPA_DATA_DIR").map(PathBuf::from);
        let Some(data_dir) = self.data_dir.clone().or(env_dir).or(platform_data_dir()) else {
            return writeln!(out, "configuración inválida: sin directorio de datos");
        };
        writeln!(
            out,
            "Consultando FreeLLMAPI (puede tardar hasta 2 minutos)..."
        )?;
        out.flush()?;
        let mut err = Vec::new();
        run_explain_local(&self.repo, &data_dir, true, &mut &mut *out, &mut err)?;
        out.write_all(&err)
    }

    fn commits(&self, out: &mut dyn Write) -> io::Result<()> {
        match GitProvider::new(&self.repo).and_then(|git| git.list_commits()) {
            Ok(commits) => {
                for commit in commits {
                    writeln!(out, "{} {}", commit.short_hash, commit.subject)?;
                }
                Ok(())
            }
            Err(error) => writeln!(out, "{error}"),
        }
    }

    fn compare(&self, from: &str, to: &str, out: &mut dyn Write) -> io::Result<()> {
        match GitProvider::new(&self.repo).and_then(|git| git.compare_refs(from, to)) {
            Ok(files) if files.is_empty() => {
                writeln!(out, "sin archivos cambiados entre {from} y {to}")
            }
            Ok(files) => {
                for file in files {
                    writeln!(out, "{file}")?;
                }
                Ok(())
            }
            Err(error) => writeln!(out, "{error}"),
        }
    }
}
