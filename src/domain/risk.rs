use crate::domain::EvidenceRef;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RiskKind {
    Todo,
    LargeFile,
    MissingLockfile,
}

impl RiskKind {
    /// Nombre legible del grupo de riesgos, compartido por la web y la terminal.
    pub fn label(self) -> &'static str {
        match self {
            RiskKind::Todo => "TODO / FIXME",
            RiskKind::LargeFile => "Archivos grandes",
            RiskKind::MissingLockfile => "Falta lockfile",
        }
    }

    /// Orden de presentación: primero lo estructural, al final los TODO.
    pub const ORDER: [RiskKind; 3] = [
        RiskKind::MissingLockfile,
        RiskKind::LargeFile,
        RiskKind::Todo,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Info,
    Warn,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RiskFacts {
    pub kind: RiskKind,
    pub message: String,
    pub severity: Severity,
    pub evidence: Vec<EvidenceRef>,
}
