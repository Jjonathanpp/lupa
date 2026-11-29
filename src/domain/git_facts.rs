use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitFacts {
    pub branch: String,
    pub head: String,
    pub head_full: String,
    pub last_commit_subject: String,
    pub commit_count: u32,
    pub dirty: bool,
}
