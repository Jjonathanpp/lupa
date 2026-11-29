use crate::domain::{Claim, ManifestInfo};
use crate::errors::Result;
use crate::evidence::{claim, read_text};
use std::path::Path;

pub const KNOWN_SPDX: &[&str] = &[
    "MIT",
    "Apache-2.0",
    "BSD-3-Clause",
    "GPL-3.0",
    "MPL-2.0",
    "ISC",
    "Unlicense",
];

const MANIFESTS: &[(&str, &str, u32)] = &[
    ("Cargo.toml", "Rust", 10),
    ("package.json", "JavaScript", 20),
    ("pyproject.toml", "Python", 30),
    ("setup.py", "Python", 30),
    ("requirements.txt", "Python", 30),
    ("go.mod", "Go", 40),
    ("pom.xml", "Java", 50),
    ("build.gradle", "Java", 50),
    ("build.gradle.kts", "Kotlin", 50),
    ("CMakeLists.txt", "C/C++", 90),
    ("Makefile", "C/C++", 90),
];

#[derive(Debug, Default)]
pub struct ManifestFacts {
    pub languages: Vec<Claim>,
    pub manifests: Vec<ManifestInfo>,
    pub license: Option<Claim>,
}

fn line_of(text: &str, needle: &str) -> u32 {
    text.lines()
        .position(|line| line.contains(needle))
        .map(|index| index as u32 + 1)
        .unwrap_or(1)
}

pub fn license_from_text(text: &str, path: &str) -> Option<Claim> {
    text.lines().enumerate().find_map(|(index, line)| {
        let value = if let Some((key, value)) = line.split_once('=') {
            if key.trim() != "license" {
                return None;
            }
            value
        } else if let Some((key, value)) = line.split_once(':') {
            if key.trim().trim_matches(['"', '\'']) != "license" {
                return None;
            }
            value
        } else {
            return None;
        };
        let spdx = value.trim().trim_matches(['"', '\'', ',']);
        KNOWN_SPDX
            .iter()
            .find(|known| **known == spdx)
            .map(|known| claim(*known, path, Some(index as u32 + 1)))
    })
}

pub fn detect(repo: &Path) -> Result<ManifestFacts> {
    let mut ranked: Vec<(u32, String, Claim)> = Vec::new();
    let mut infos = Vec::new();
    let mut license = None;

    for (path, language, precedence) in MANIFESTS {
        if !repo.join(path).is_file() {
            continue;
        }
        let text = read_text(repo, path)?;
        let line = match *path {
            "Cargo.toml" => line_of(&text, "name ="),
            "package.json" => line_of(&text, "\"name\""),
            _ => 1,
        };
        let detected_language = if *path == "package.json" {
            if repo.join("tsconfig.json").is_file() || text.contains("typescript") {
                "TypeScript"
            } else {
                "JavaScript"
            }
        } else {
            *language
        };
        ranked.push((
            *precedence,
            (*path).to_string(),
            claim(detected_language, *path, Some(line)),
        ));
        infos.push(ManifestInfo {
            path: (*path).to_string(),
            kind: "manifest".to_string(),
            line,
        });
        if license.is_none() {
            license = license_from_text(&text, path);
        }
    }

    let has_other = ranked.iter().any(|(_, _, item)| item.text != "C/C++");
    let ranked = if has_other {
        ranked
            .into_iter()
            .filter(|(_, _, item)| item.text != "C/C++")
            .collect()
    } else {
        ranked
    };
    let sorted = {
        let mut ordered = ranked;
        ordered.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
        ordered
    };
    let languages = sorted
        .into_iter()
        .take(3)
        .map(|(_, _, item)| item)
        .collect();

    for (path, kind) in [
        ("Dockerfile", "aux"),
        ("Cargo.lock", "lockfile"),
        ("package-lock.json", "lockfile"),
        ("yarn.lock", "lockfile"),
        ("pnpm-lock.yaml", "lockfile"),
        ("go.sum", "lockfile"),
    ] {
        if repo.join(path).is_file() {
            infos.push(ManifestInfo {
                path: path.to_string(),
                kind: kind.to_string(),
                line: 1,
            });
        }
    }
    infos.retain(|item| {
        if item.kind == "manifest" {
            read_text(repo, &item.path)
                .map(|text| text.lines().count() >= item.line as usize)
                .unwrap_or(false)
        } else {
            repo.join(&item.path).is_file()
        }
    });
    infos.sort_by(|a, b| a.path.cmp(&b.path));

    Ok(ManifestFacts {
        languages,
        manifests: infos,
        license,
    })
}
