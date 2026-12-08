use crate::redaction::redact;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffLine {
    pub text: String,
    pub old_line: Option<usize>,
    pub new_line: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffFile {
    pub path: String,
    pub lines: Vec<DiffLine>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnifiedDiff {
    pub files: Vec<DiffFile>,
}

impl UnifiedDiff {
    /// Renderiza el diff redactando el texto: el modelo conserva el contenido
    /// crudo para que los chequeos deterministicos puedan analizarlo, y la
    /// presentacion aplica la politica de privacidad al publicar.
    pub fn render(&self) -> String {
        let mut out = String::new();
        for file in &self.files {
            let path = redact(&file.path);
            for line in &file.lines {
                let link = line
                    .new_line
                    .or(line.old_line)
                    .map(|n| format!("{path}:{n}"))
                    .unwrap_or_else(|| path.clone());
                out.push_str(&link);
                out.push(' ');
                out.push_str(&redact(&line.text));
                out.push('\n');
            }
        }
        out
    }
}
