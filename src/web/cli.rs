use crate::errors::{LupaError, Result};
use crate::web::config::DEFAULT_PORT;
use std::env;
use std::ffi::OsStr;
use std::path::PathBuf;

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Command {
    Radar,
    Doctor,
    Commits,
    Compare { from: String, to: String },
    Diff { from: String, to: String },
    Checks { from: String, to: String },
    Review { from: String, to: String },
    Export { from: String, to: String },
    History,
    Tui,
}

impl Command {
    /// Nombre del subcomando que necesita un rango de refs, si aplica.
    fn range_label(&self) -> Option<&'static str> {
        match self {
            Command::Radar
            | Command::Doctor
            | Command::Commits
            | Command::History
            | Command::Tui => None,
            Command::Compare { .. } => Some("compare"),
            Command::Diff { .. } => Some("diff"),
            Command::Checks { .. } => Some("checks"),
            Command::Review { .. } => Some("review"),
            Command::Export { .. } => Some("export"),
        }
    }

    /// Reconstruye el subcomando con el rango ya resuelto.
    fn with_range(self, from: String, to: String) -> Self {
        match self {
            Command::Compare { .. } => Command::Compare { from, to },
            Command::Diff { .. } => Command::Diff { from, to },
            Command::Checks { .. } => Command::Checks { from, to },
            Command::Review { .. } => Command::Review { from, to },
            Command::Export { .. } => Command::Export { from, to },
            other @ (Command::Radar
            | Command::Doctor
            | Command::Commits
            | Command::History
            | Command::Tui) => other,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Args {
    pub command: Option<Command>,
    pub repo: PathBuf,
    pub serve: bool,
    pub port: u16,
    pub data_dir: Option<PathBuf>,
    pub explain: bool,
    pub yes: bool,
}

/// Parseo manual: mantiene el panel por líneas y no añade dependencias.
pub fn parse_args() -> Result<Args> {
    parse_args_from(env::args_os().skip(1))
}

fn invalid_argument() -> LupaError {
    LupaError::InvalidConfig("argumento no válido".to_string())
}

pub fn parse_args_from<I, S>(args: I) -> Result<Args>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let mut command = None;
    let mut repo = PathBuf::from(".");
    let mut serve = false;
    let mut port = DEFAULT_PORT;
    let mut data_dir = None;
    let mut explain = false;
    let mut yes = false;
    let mut args = args.into_iter().peekable();

    // Subcomando opcional al inicio (hito 3+). Mantiene compatibilidad con flags.
    if let Some(first) = args.peek() {
        let first_str = first.as_ref().to_str().ok_or_else(invalid_argument)?;
        match first_str {
            "radar" => {
                command = Some(Command::Radar);
                args.next();
            }
            "doctor" => {
                command = Some(Command::Doctor);
                args.next();
            }
            "commits" => {
                command = Some(Command::Commits);
                args.next();
            }
            "compare" => {
                command = Some(Command::Compare {
                    from: String::new(),
                    to: String::new(),
                });
                args.next();
            }
            "diff" => {
                command = Some(Command::Diff {
                    from: String::new(),
                    to: String::new(),
                });
                args.next();
            }
            "checks" => {
                command = Some(Command::Checks {
                    from: String::new(),
                    to: String::new(),
                });
                args.next();
            }
            "review" => {
                command = Some(Command::Review {
                    from: String::new(),
                    to: String::new(),
                });
                args.next();
            }
            "export" => {
                command = Some(Command::Export {
                    from: String::new(),
                    to: String::new(),
                });
                args.next();
            }
            "history" => {
                command = Some(Command::History);
                args.next();
            }
            "tui" => {
                command = Some(Command::Tui);
                args.next();
            }
            _ => {}
        }
    }

    let mut compare_from: Option<String> = None;
    let mut compare_to: Option<String> = None;

    while let Some(arg) = args.next() {
        let arg = arg.as_ref().to_str().ok_or_else(invalid_argument)?;
        match arg {
            "--repo" => {
                let value = args
                    .next()
                    .ok_or_else(|| LupaError::InvalidConfig("--repo sin valor".to_string()))?;
                let value = value.as_ref().to_str().ok_or_else(invalid_argument)?;
                repo = PathBuf::from(value);
            }
            "--serve" => serve = true,
            "--explain" => explain = true,
            "--yes" => yes = true,
            "--port" => {
                let value = args
                    .next()
                    .ok_or_else(|| LupaError::InvalidConfig("--port sin valor".to_string()))?;
                let value = value.as_ref().to_str().ok_or_else(invalid_argument)?;
                port = value.parse::<u16>().map_err(|_| {
                    LupaError::InvalidConfig("--port debe estar entre 0 y 65535".to_string())
                })?;
            }
            "--data-dir" => {
                let value = args
                    .next()
                    .ok_or_else(|| LupaError::InvalidConfig("--data-dir sin valor".to_string()))?;
                let value = value.as_ref().to_str().ok_or_else(invalid_argument)?;
                data_dir = Some(PathBuf::from(value));
            }
            "--from" => {
                let value = args
                    .next()
                    .ok_or_else(|| LupaError::InvalidConfig("--from sin valor".to_string()))?;
                let value = value.as_ref().to_str().ok_or_else(invalid_argument)?;
                compare_from = Some(value.to_string());
            }
            "--to" => {
                let value = args
                    .next()
                    .ok_or_else(|| LupaError::InvalidConfig("--to sin valor".to_string()))?;
                let value = value.as_ref().to_str().ok_or_else(invalid_argument)?;
                compare_to = Some(value.to_string());
            }
            other => {
                return Err(LupaError::InvalidConfig(format!(
                    "argumento no reconocido: {other}"
                )))
            }
        }
    }

    // `review --yes` es consentimiento explícito para enviar el dossier;
    // en el resto de comandos `--yes` sigue atado a `--explain`.
    let review = matches!(command, Some(Command::Review { .. }));
    if yes && !explain && !review {
        return Err(LupaError::InvalidConfig(
            "--yes requiere --explain".to_string(),
        ));
    }
    if let Some(label) = command.as_ref().and_then(Command::range_label) {
        let from = compare_from.ok_or_else(|| {
            LupaError::InvalidConfig(format!("--from es obligatorio para {label}"))
        })?;
        let to = compare_to
            .ok_or_else(|| LupaError::InvalidConfig(format!("--to es obligatorio para {label}")))?;
        command = command.take().map(|item| item.with_range(from, to));
    } else if compare_from.is_some() || compare_to.is_some() {
        return Err(LupaError::InvalidConfig(
            "--from/--to requieren compare, diff, checks, review o export".to_string(),
        ));
    }

    let review = matches!(command, Some(Command::Review { .. }));
    // Los subcomandos que leen o escriben datos locales aceptan --data-dir.
    let data_dir_allowed = matches!(
        command,
        Some(Command::Radar | Command::Export { .. } | Command::History | Command::Tui)
    );
    let bad_data_dir = data_dir.is_some() && !data_dir_allowed;
    if command.is_some() && (serve || bad_data_dir || ((explain || yes) && !review)) {
        return Err(LupaError::InvalidConfig(
            "subcomando no acepta esas banderas".to_string(),
        ));
    }

    Ok(Args {
        command,
        repo,
        serve,
        port,
        data_dir,
        explain,
        yes,
    })
}

#[cfg(test)]
mod tests {
    use super::Args;

    #[test]
    fn args_defaults_keep_the_line_panel() {
        let expected = Args {
            command: None,
            repo: std::path::PathBuf::from("."),
            serve: false,
            port: 7878,
            data_dir: None,
            explain: false,
            yes: false,
        };
        assert!(!expected.serve);
        assert_eq!(expected.port, 7878);
        assert!(!expected.explain);
        assert!(!expected.yes);
    }

    #[test]
    fn parse_args_from_accepts_explain_and_consent_flags() {
        let args = super::parse_args_from(["--repo", "demo", "--explain", "--yes"])
            .expect("parsear flags");

        assert_eq!(args.repo, std::path::PathBuf::from("demo"));
        assert!(args.explain);
        assert!(args.yes);
        assert!(!args.serve);
    }

    #[test]
    fn explain_without_yes_keeps_consent_unset() {
        let args = super::parse_args_from(["--explain"]).expect("parsear flags");

        assert!(args.explain);
        assert!(!args.yes);
    }

    #[cfg(windows)]
    fn invalid_arg() -> std::ffi::OsString {
        use std::os::windows::ffi::OsStringExt;
        std::ffi::OsString::from_wide(&[0xD800])
    }

    #[cfg(not(windows))]
    fn invalid_arg() -> std::ffi::OsString {
        use std::os::unix::ffi::OsStringExt;
        std::ffi::OsString::from_vec(vec![0xff])
    }

    #[test]
    fn parse_args_from_accepts_review_with_yes_as_consent() {
        let args = super::parse_args_from([
            "review", "--repo", "demo", "--from", "base", "--to", "HEAD", "--yes",
        ])
        .expect("parsear review");

        assert_eq!(
            args.command,
            Some(super::Command::Review {
                from: "base".to_string(),
                to: "HEAD".to_string(),
            })
        );
        assert!(args.yes);
        assert!(!args.explain);
    }

    #[test]
    fn parse_args_from_accepts_export_and_data_dir() {
        let args = super::parse_args_from([
            "export",
            "--repo",
            "demo",
            "--from",
            "base",
            "--to",
            "HEAD",
            "--data-dir",
            "datos",
        ])
        .expect("parsear export");

        assert_eq!(
            args.command,
            Some(super::Command::Export {
                from: "base".to_string(),
                to: "HEAD".to_string(),
            })
        );
        assert_eq!(args.data_dir, Some(std::path::PathBuf::from("datos")));
    }

    #[test]
    fn parse_args_from_accepts_history_with_data_dir() {
        let args = super::parse_args_from(["history", "--repo", "demo", "--data-dir", "datos"])
            .expect("parsear history");

        assert_eq!(args.command, Some(super::Command::History));
        assert_eq!(args.data_dir, Some(std::path::PathBuf::from("datos")));
    }

    #[test]
    fn review_without_range_requires_from() {
        let error = super::parse_args_from(["review", "--repo", "demo"]).unwrap_err();

        assert_eq!(
            error.to_string(),
            "configuración inválida: --from es obligatorio para review"
        );
    }

    #[test]
    fn parse_args_from_rejects_yes_without_explain() {
        let error = super::parse_args_from(["--repo", "demo", "--yes"]).unwrap_err();

        assert_eq!(
            error.to_string(),
            "configuración inválida: --yes requiere --explain"
        );
    }

    #[test]
    fn invalid_unicode_argument_returns_error() {
        assert!(super::parse_args_from(vec![invalid_arg()]).is_err());
    }
}
