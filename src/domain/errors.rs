use thiserror::Error;

#[derive(Debug, Error)]
pub enum LupaError {
    #[error("repo inválido: {0}")]
    InvalidRepo(String),
    #[error("git no disponible: {0}")]
    GitUnavailable(String),
    #[error("git falló: {0}")]
    GitFailed(String),
    #[error("configuración inválida: {0}")]
    InvalidConfig(String),
    #[error("caché corrupta: {0}")]
    CorruptCache(String),
    #[error("entrada/salida: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("UTF-8: {0}")]
    Utf8(#[from] std::string::FromUtf8Error),
}

pub type Result<T> = std::result::Result<T, LupaError>;

impl LupaError {
    pub fn exit_code(&self) -> i32 {
        match self {
            Self::InvalidRepo(_) => 2,
            Self::GitUnavailable(_) => 3,
            Self::InvalidConfig(_) => 4,
            Self::CorruptCache(_) => 5,
            _ => 1,
        }
    }
}
