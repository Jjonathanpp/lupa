use crate::domain::Claim;
use crate::errors::Result;
use crate::evidence::{claim, read_text};
use crate::facts::manifest::ManifestFacts;
use std::path::Path;

const PREFIXES: &[&str] = &["cargo run", "npm run", "python", "go run", "docker run", "make"];

fn readme_name(repo: &Path) -> Option<String> {
    std::fs::read_dir(repo)
        .ok()?
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            name.to_ascii_lowercase()
                .starts_with("readme")
                .then_some(name)
        })
        .min()
}

pub fn start_commands(repo: &Path, manifests: &ManifestFacts) -> Result<Vec<Claim>> {
    let mut found = Vec::new();
    if let Some(name) = readme_name(repo) {
        let text = read_text(repo, &name)?;
        for (index, line) in text.lines().enumerate() {
            let trimmed = line.trim_start();
            if PREFIXES.iter().any(|prefix| trimmed.starts_with(prefix)) {
                found.push(claim(trimmed.to_string(), name.clone(), Some(index as u32 + 1)));
            }
        }
    }
    if found.is_empty() {
        let defaults = [
            ("Cargo.toml", "cargo run"),
            ("go.mod", "go run ."),
            ("main.py", "python main.py"),
        ];
        for (path, command) in defaults {
            if manifests.manifests.iter().any(|item| item.path == path)
                || repo.join(path).is_file()
            {
                found.push(claim(command, path, Some(1)));
            }
        }
        if manifests
            .manifests
            .iter()
            .any(|item| item.path == "package.json")
        {
            found.push(claim("npm start", "package.json", Some(1)));
        }
    }
    let total = found.len();
    let mut kept: Vec<Claim> = found.into_iter().take(3).collect();
    if total > 3 {
        if let Some(last) = kept.last_mut() {
            last.text = format!("{} +{} más", last.text, total - 3);
        }
    }
    Ok(kept)
}
