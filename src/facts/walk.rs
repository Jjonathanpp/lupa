use crate::domain::{Claim, FolderNode};
use crate::errors::Result;
use crate::evidence::claim;
use std::path::Path;

const EXCLUDED_DIRS: &[&str] = &[
    ".git",
    "target",
    "node_modules",
    "dist",
    "build",
    ".venv",
    "vendor",
];
const EXCLUDED_EXT: &[&str] = &["exe", "dll", "pdb", "png", "jpg"];

fn walk_paths(repo: &Path, relative: &str, depth: usize, dirs_only: bool) -> Vec<String> {
    if depth == 0 {
        return Vec::new();
    }
    let dir = if relative.is_empty() {
        repo.to_path_buf()
    } else {
        repo.join(relative)
    };
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(_) => return Vec::new(),
    };
    let mut names: Vec<(String, std::fs::FileType)> = entries
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| {
            entry
                .file_type()
                .ok()
                .map(|kind| (entry.file_name().to_string_lossy().into_owned(), kind))
        })
        .collect();
    names.sort_by(|a, b| a.0.cmp(&b.0));

    names
        .into_iter()
        .flat_map(|(name, kind)| {
            if kind.is_symlink() {
                return Vec::new();
            }
            let child = if relative.is_empty() {
                name.clone()
            } else {
                format!("{relative}/{name}")
            };
            if kind.is_dir() {
                if EXCLUDED_DIRS.contains(&name.as_str()) {
                    Vec::new()
                } else if dirs_only {
                    let nested = walk_paths(repo, &child, depth - 1, true);
                    std::iter::once(child).chain(nested).collect()
                } else {
                    walk_paths(repo, &child, depth - 1, false)
                }
            } else if dirs_only {
                Vec::new()
            } else {
                vec![child]
            }
        })
        .collect()
}

fn excluded_file(path: &str) -> bool {
    path.rsplit_once('.')
        .map(|(_, ext)| EXCLUDED_EXT.contains(&ext.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

pub fn files(repo: &Path, max_depth: usize, max_files: usize) -> Vec<String> {
    walk_paths(repo, "", max_depth, false)
        .into_iter()
        .filter(|path| !excluded_file(path))
        .take(max_files)
        .collect()
}

pub fn describe(repo: &Path) -> Result<(Vec<FolderNode>, Vec<Claim>)> {
    let folder_map = walk_paths(repo, "", 2, true)
        .into_iter()
        .take(20)
        .map(|path| FolderNode {
            note: format!("{path}/"),
            path,
        })
        .collect();
    let key_files = files(repo, 1, 10)
        .into_iter()
        .take(5)
        .map(|path| claim(path.clone(), path, Some(1)))
        .collect();
    Ok((folder_map, key_files))
}
