mod support;

use lupa::cache;
use lupa::git::GitProvider;
use lupa::radar;
use std::path::{Path, PathBuf};
use support::{commit_all, init_git, TempRepo};

#[cfg(windows)]
struct JunctionGuard(PathBuf);

#[cfg(windows)]
impl Drop for JunctionGuard {
    fn drop(&mut self) {
        // Borra solo el punto de unión; nunca su destino.
        let _ = std::fs::remove_dir(&self.0);
    }
}

#[cfg(windows)]
fn create_junction(link: &Path, target: &Path) -> JunctionGuard {
    let output = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(link.as_os_str())
        .arg(target.as_os_str())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "mklink /J: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    JunctionGuard(link.to_path_buf())
}

fn seed_repo() -> TempRepo {
    let repo = TempRepo::new();
    init_git(&repo.path);
    repo.write(
        "Cargo.toml",
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n",
    );
    repo.write("README.md", "# demo\n");
    commit_all(&repo.path, "init");
    repo
}

#[cfg(windows)]
#[test]
fn radar_cache_rejects_junction_parent_instead_of_writing_outside() {
    let repo = seed_repo();
    let data = TempRepo::new();
    let outside = TempRepo::new();
    let _junction = create_junction(&data.path.join("cache"), &outside.path);
    let git = GitProvider::new(&repo.path).expect("git");

    let result = cache::load_or_build(&repo.path, &git, &data.path, || {
        radar::build_card(&repo.path, &git)
    });

    assert!(
        result.is_err(),
        "un junction en cache debe fallar cerrado, no escribir fuera"
    );
    assert!(
        !outside.path.join("radar").exists(),
        "la caché radar no debe atravesar el junction"
    );
}

#[test]
fn radar_cache_replaces_hard_linked_leaf_instead_of_overwriting_outside() {
    let repo = seed_repo();
    let data = TempRepo::new();
    let outside = TempRepo::new();
    let git = GitProvider::new(&repo.path).expect("git");
    let card = radar::build_card(&repo.path, &git).expect("ficha");
    let leaf = data
        .path
        .join("cache")
        .join("radar")
        .join(format!("{}.json", card.fingerprint));
    let victim = outside.path.join("victima.json");
    std::fs::create_dir_all(leaf.parent().unwrap()).unwrap();
    std::fs::write(&victim, b"contenido original").unwrap();
    std::fs::hard_link(&victim, &leaf).expect("enlace duro");

    let result = cache::load_or_build(&repo.path, &git, &data.path, || {
        radar::build_card(&repo.path, &git)
    });

    assert_eq!(
        std::fs::read(&victim).unwrap(),
        b"contenido original",
        "la caché no debe sobrescribir el archivo enlazado"
    );
    let saved = std::fs::read(&leaf).expect("la caché debe escribir su propia entrada");
    assert!(
        String::from_utf8_lossy(&saved).contains(&card.fingerprint),
        "la entrada guardada debe ser la ficha, no el archivo enlazado"
    );
    assert!(
        !std::fs::symlink_metadata(&leaf)
            .unwrap()
            .file_type()
            .is_symlink(),
        "la hoja debe quedar como archivo normal"
    );
    assert!(result.is_ok(), "la escritura atómica debe completarse");
}
