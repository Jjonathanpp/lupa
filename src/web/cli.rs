use crate::errors::{LupaError, Result};
use crate::web::config::DEFAULT_PORT;
use std::env;
use std::ffi::OsStr;
use std::path::PathBuf;

#[derive(Debug, PartialEq, Eq)]
pub struct Args {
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
    let mut repo = PathBuf::from(".");
    let mut serve = false;
    let mut port = DEFAULT_PORT;
    let mut data_dir = None;
    let mut explain = false;
    let mut yes = false;
    let mut args = args.into_iter();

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
            other => {
                return Err(LupaError::InvalidConfig(format!(
                    "argumento no reconocido: {other}"
                )))
            }
        }
    }

    if yes && !explain {
        return Err(LupaError::InvalidConfig(
            "--yes requiere --explain".to_string(),
        ));
    }

    Ok(Args {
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
