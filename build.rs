use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// Genera una tabla de activos embebidos para que el servidor no dependa del
/// directorio de trabajo al servir la SPA compilada.
fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let static_dir = manifest_dir
        .join("src")
        .join("interfaces")
        .join("web")
        .join("static");
    println!("cargo:rerun-if-changed=src/interfaces/web/static");
    println!("cargo:rerun-if-changed=src/interfaces/web/static/assets");
    println!("cargo:rerun-if-changed=src/interfaces/web/static/index.html");

    let mut files = Vec::new();
    collect_files(&static_dir, &static_dir, &mut files);
    files.sort();
    if files.is_empty() {
        panic!(
            "no hay activos en src/interfaces/web/static; ejecuta npm --prefix frontend run build"
        );
    }
    for file in &files {
        println!("cargo:rerun-if-changed=src/interfaces/web/static/{file}");
    }

    let mut generated = String::from("pub static STATIC_FILES: &[(&str, &[u8])] = &[\n");
    for entry in &files {
        let rel = entry.replace('\\', "/");
        generated.push_str(&format!(
            "    ({:?}, include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/src/interfaces/web/static/{}\"))),\n",
            rel, rel
        ));
    }
    generated.push_str("];\n");

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    fs::write(out_dir.join("static_assets.rs"), generated).expect("escribir activos embebidos");
}

fn collect_files(root: &Path, dir: &Path, files: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path.file_name().and_then(|name| name.to_str()) == Some(".vite") {
                continue;
            }
            collect_files(root, &path, files);
        } else if path.is_file() {
            if let Ok(rel) = path.strip_prefix(root) {
                files.push(rel.to_string_lossy().replace('\\', "/"));
            }
        }
    }
}
