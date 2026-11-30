use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Compara solo contenido de archivos, sin `.git` ni metadatos:
/// `git status` puede refrescar su índice y eso no es una escritura de la app.
pub fn snapshot_files(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    walk(root, root, &mut files);
    files
}

fn walk(dir: &Path, root: &Path, files: &mut BTreeMap<PathBuf, Vec<u8>>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        if name == ".git" {
            continue;
        }
        let path = entry.path();
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            walk(&path, root, files);
        } else if kind.is_file() {
            let Ok(relative) = path.strip_prefix(root) else {
                continue;
            };
            if let Ok(bytes) = std::fs::read(&path) {
                files.insert(relative.to_path_buf(), bytes);
            }
        }
    }
}
