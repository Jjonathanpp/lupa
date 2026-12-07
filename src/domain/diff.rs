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
    pub fn render(&self) -> String {
        let mut out = String::new();
        for file in &self.files {
            for line in &file.lines {
                let link = line
                    .new_line
                    .or(line.old_line)
                    .map(|n| format!("{}:{}", file.path, n))
                    .unwrap_or_else(|| file.path.clone());
                out.push_str(&link);
                out.push(' ');
                out.push_str(&line.text);
                out.push('\n');
            }
        }
        out
    }
}
