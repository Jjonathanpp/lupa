mod support;

use lupa::domain::RadarCard;
use lupa::errors::LupaError;
use lupa::fingerprint::compute_fingerprint;
use lupa::git::GitProvider;
use sha2::{Digest, Sha256};
use std::cell::Cell;
use std::fs;
use std::path::{Path, PathBuf};
use support::{commit_all, init_git, TempRepo};

const POISON: [&str; 5] = [
    "sk-claim-111",
    "sk-risk-222",
    "sk-branch-333",
    "sk-note-444",
    "../../secret.txt",
];

fn seed_repo() -> TempRepo {
    let repo = TempRepo::new();
    init_git(&repo.path);
    repo.write(
        "Cargo.toml",
        "[package]\nname = \"tmp\"\nversion = \"0.1.0\"\nlicense = \"MIT\"\n",
    );
    repo.write("README.md", "# demo\n\ncargo run\nTODO revisar\n");
    repo.write("src/lib.rs", "pub fn nada() {}\n");
    commit_all(&repo.path, "init");
    repo
}

// Sin README: root_file elegira LICENSE cuando aparezca.
// LICENSE esta ignorado, asi que cambiarlo no cambia git status.
fn seed_repo_without_readme() -> TempRepo {
    let repo = TempRepo::new();
    init_git(&repo.path);
    repo.write(".gitignore", "LICENSE\n");
    repo.write(
        "Cargo.toml",
        "[package]\nname = \"tmp\"\nversion = \"0.1.0\"\nlicense = \"MIT\"\n",
    );
    repo.write("src/lib.rs", "pub fn nada() {}\n");
    commit_all(&repo.path, "init");
    repo
}

// Espejo del index_path privado de src/cache.rs.
fn index_path(repo: &Path, cache: &Path) -> PathBuf {
    let canonical = repo.canonicalize().unwrap();
    let digest = Sha256::digest(canonical.to_string_lossy().as_bytes());
    cache
        .join("cache")
        .join("radar")
        .join("latest")
        .join(format!("{}.json", lupa::evidence::hex(digest.as_slice())))
}

fn card_path(cache: &Path, fingerprint: &str) -> PathBuf {
    cache
        .join("cache")
        .join("radar")
        .join(format!("{fingerprint}.json"))
}

fn write_index(cache: &Path, repo: &Path, head_full: &str, dirty: bool, fingerprint: &str) {
    let index = index_path(repo, cache);
    fs::create_dir_all(index.parent().unwrap()).unwrap();
    fs::write(
        index,
        serde_json::json!({
            "fingerprint": fingerprint,
            "head_full": head_full,
            "dirty": dirty,
        })
        .to_string(),
    )
    .unwrap();
}

fn build_and_cache(repo: &TempRepo, git: &GitProvider, cache: &TempRepo) -> RadarCard {
    lupa::cache::load_or_build(&repo.path, git, &cache.path, || {
        lupa::radar::build_card(&repo.path, git)
    })
    .unwrap()
}

fn poisoned(card: &RadarCard) -> RadarCard {
    let mut poisoned = card.clone();
    poisoned
        .facts
        .start_commands
        .first_mut()
        .expect("seed sin start_commands")
        .text = "password=sk-claim-111".into();
    poisoned
        .facts
        .risks
        .first_mut()
        .expect("seed sin riesgos")
        .message = "TODO token=sk-risk-222".into();
    poisoned.facts.git.branch = "feature/api-key=sk-branch-333".into();
    let node = poisoned
        .facts
        .folder_map
        .first_mut()
        .expect("seed sin folder_map");
    node.note = "nota password=sk-note-444".into();
    node.path = "../../secret.txt".into();
    poisoned
}

fn poison_all_evidence_paths(card: &RadarCard) -> RadarCard {
    let mut dirty = card.clone();
    let unsafe_path = "../../secret.txt".to_string();

    for claim in dirty
        .facts
        .languages
        .iter_mut()
        .chain(dirty.facts.license.iter_mut())
        .chain(dirty.facts.entry_points.iter_mut())
        .chain(dirty.facts.start_commands.iter_mut())
        .chain(dirty.facts.tests_detected.iter_mut())
        .chain(dirty.facts.ci_detected.iter_mut())
        .chain(dirty.facts.key_files.iter_mut())
    {
        if let Some(reference) = claim.evidence.first_mut() {
            reference.path = unsafe_path.clone();
        }
    }
    for manifest in &mut dirty.facts.manifests {
        manifest.path = unsafe_path.clone();
    }
    for risk in &mut dirty.facts.risks {
        if let Some(reference) = risk.evidence.first_mut() {
            reference.path = unsafe_path.clone();
        }
    }
    for node in &mut dirty.facts.folder_map {
        node.path = unsafe_path.clone();
    }
    dirty
}

fn read_index_json(repo: &Path, cache: &Path) -> serde_json::Value {
    serde_json::from_slice(&fs::read(index_path(repo, cache)).unwrap()).unwrap()
}

fn assert_clean_card(card: &RadarCard) {
    let json = serde_json::to_string(card).unwrap();
    for marker in POISON {
        assert!(
            !json.contains(marker),
            "secreto/ruta sin sanear en la ficha: {marker}"
        );
    }
}

fn assert_clean_file(path: &Path) {
    let text = fs::read_to_string(path).unwrap();
    for marker in POISON {
        assert!(
            !text.contains(marker),
            "secreto/ruta sin sanear en el JSON persistido: {marker}"
        );
    }
}

enum Escape {
    Traversal,
    Absolute,
}

fn assert_escape_rejected(kind: Escape) {
    let repo = seed_repo();
    let cache = TempRepo::new();
    let git = GitProvider::new(&repo.path).unwrap();
    let clean = build_and_cache(&repo, &git, &cache);

    let (fingerprint, decoy) = match kind {
        Escape::Traversal => ("../../escape".to_string(), cache.path.join("escape.json")),
        Escape::Absolute => {
            let decoy = cache.path.join("absolute-decoy.json");
            let as_text = decoy.to_string_lossy().replace('\\', "/");
            let fingerprint = as_text.strip_suffix(".json").unwrap().to_string();
            (fingerprint, decoy)
        }
    };

    // Decoy valido: si la ruta se construye sin validar, hoy se sirve.
    let decoy_card = RadarCard {
        fingerprint: fingerprint.clone(),
        ..clean.clone()
    };
    fs::write(&decoy, serde_json::to_vec(&decoy_card).unwrap()).unwrap();
    write_index(
        &cache.path,
        &repo.path,
        &git.head_full().unwrap(),
        false,
        &fingerprint,
    );

    let result = lupa::cache::read_cached(&repo.path, &cache.path, &git.facts().unwrap());
    assert!(
        matches!(result, Err(LupaError::CorruptCache(_))),
        "fingerprint aceptado fuera de cache/radar: {fingerprint:?}"
    );
}

#[test]
fn index_fingerprint_cannot_escape_cards_dir() {
    assert_escape_rejected(Escape::Traversal);
    assert_escape_rejected(Escape::Absolute);
}

#[test]
fn save_rejects_unsafe_card_fingerprint_before_writing() {
    let repo = seed_repo();
    let cache = TempRepo::new();
    let git = GitProvider::new(&repo.path).unwrap();
    let escape = cache.path.join("escape.json");

    let result = lupa::cache::load_or_build(&repo.path, &git, &cache.path, || {
        let mut card = lupa::radar::build_card(&repo.path, &git).unwrap();
        card.fingerprint = "../../escape".into();
        Ok(card)
    });

    assert!(
        matches!(result, Err(LupaError::CorruptCache(_))),
        "la frontera de save acepto un fingerprint con traversal"
    );
    assert!(!escape.exists(), "ficha escrita fuera de cache/radar");
}

#[test]
fn content_change_with_identical_git_facts_forces_rebuild() {
    let repo = seed_repo_without_readme();
    let cache = TempRepo::new();
    let git = GitProvider::new(&repo.path).unwrap();

    let calls = Cell::new(0);
    let first = lupa::cache::load_or_build(&repo.path, &git, &cache.path, || {
        calls.set(calls.get() + 1);
        lupa::radar::build_card(&repo.path, &git)
    })
    .unwrap();
    assert_eq!(calls.get(), 1);

    let before = git.facts().unwrap();
    let first_fp = first.fingerprint.clone();

    // Aporta a la huella (root_file -> LICENSE), pero esta en .gitignore.
    repo.write("LICENSE", "MIT\n");
    let after = git.facts().unwrap();
    assert_eq!(before, after, "los GitFacts no deben cambiar");
    assert!(!after.dirty);
    assert_ne!(
        compute_fingerprint(&repo.path, &first.facts, &after.head_full, after.dirty).unwrap(),
        first_fp,
        "el fixture debe cambiar realmente la huella"
    );

    let rebuild_calls = Cell::new(0);
    let second = lupa::cache::load_or_build(&repo.path, &git, &cache.path, || {
        rebuild_calls.set(rebuild_calls.get() + 1);
        lupa::radar::build_card(&repo.path, &git)
    })
    .unwrap();

    assert_eq!(
        rebuild_calls.get(),
        1,
        "se sirvio cache con contenido viejo"
    );
    assert!(
        !second.from_cache,
        "from_cache debe ser false tras recalcular"
    );
    assert_ne!(second.fingerprint, first_fp);
}

#[test]
fn cached_card_must_match_repo_id_and_all_git_facts() {
    let repo = seed_repo();
    let cache = TempRepo::new();
    let git = GitProvider::new(&repo.path).unwrap();
    let first = build_and_cache(&repo, &git, &cache);
    let path = card_path(&cache.path, &first.fingerprint);

    let mut value: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    value["repo_id"] = serde_json::json!("otro-repo");
    value["facts"]["git"]["branch"] = serde_json::json!("otra-rama");
    value["facts"]["git"]["commit_count"] = serde_json::json!(9999);
    fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();

    let current = git.facts().unwrap();
    let rejected = lupa::cache::read_cached(&repo.path, &cache.path, &current);
    assert!(
        matches!(rejected, Err(LupaError::CorruptCache(_))),
        "se aceptaron repo_id/git distintos a los del repo solicitado"
    );

    let calls = Cell::new(0);
    let rebuilt = lupa::cache::load_or_build(&repo.path, &git, &cache.path, || {
        calls.set(calls.get() + 1);
        lupa::radar::build_card(&repo.path, &git)
    })
    .unwrap();
    assert_eq!(calls.get(), 1);
    assert!(!rebuilt.from_cache);
    assert_eq!(rebuilt.facts.git, current);
}

#[test]
fn poisoned_card_from_builder_is_redacted_before_persisting() {
    let repo = seed_repo();
    let cache = TempRepo::new();
    let git = GitProvider::new(&repo.path).unwrap();
    let clean = build_and_cache(&repo, &git, &cache);
    let poisoned = poisoned(&clean);

    // Fuerza miss sin borrar la ficha: el builder devuelve datos contaminados.
    fs::remove_file(index_path(&repo.path, &cache.path)).unwrap();

    let result = lupa::cache::load_or_build(&repo.path, &git, &cache.path, || Ok(poisoned.clone()));
    let card = result.expect("el builder contaminado debe redactarse y devolverse");
    assert_clean_card(&card);
    assert_clean_file(&card_path(&cache.path, &clean.fingerprint));
}

#[test]
fn unredacted_cached_json_is_rebuilt_or_sanitized_and_cleaned() {
    let repo = seed_repo();
    let cache = TempRepo::new();
    let git = GitProvider::new(&repo.path).unwrap();
    let first = build_and_cache(&repo, &git, &cache);
    let path = card_path(&cache.path, &first.fingerprint);

    // Simula una ficha escrita por la version vulnerable.
    fs::write(&path, serde_json::to_vec(&poisoned(&first)).unwrap()).unwrap();

    let calls = Cell::new(0);
    let served = lupa::cache::load_or_build(&repo.path, &git, &cache.path, || {
        calls.set(calls.get() + 1);
        lupa::radar::build_card(&repo.path, &git)
    })
    .unwrap();

    assert_clean_card(&served);
    assert_clean_file(&path);
    assert!(
        served.from_cache || calls.get() == 1,
        "estado inconsistente: from_cache={} calls={}",
        served.from_cache,
        calls.get()
    );
}

#[test]
fn corrupt_json_errors_do_not_echo_content() {
    let repo = seed_repo();
    let cache = TempRepo::new();
    let git = GitProvider::new(&repo.path).unwrap();
    let first = build_and_cache(&repo, &git, &cache);

    // dirty esperaba bool; serde incluye el string en el mensaje de error.
    let index = index_path(&repo.path, &cache.path);
    fs::write(
        &index,
        "{\"fingerprint\":\"abc\",\"head_full\":\"x\",\"dirty\":\"sk-index-777\"}",
    )
    .unwrap();
    let err = lupa::cache::read_cached(&repo.path, &cache.path, &git.facts().unwrap()).unwrap_err();
    assert!(matches!(err, LupaError::CorruptCache(_)));
    assert!(
        !err.to_string().contains("sk-index-777"),
        "el error del indice filtro contenido: {err}"
    );

    write_index(
        &cache.path,
        &repo.path,
        &git.head_full().unwrap(),
        false,
        &first.fingerprint,
    );
    let card = card_path(&cache.path, &first.fingerprint);
    let mut value: serde_json::Value = serde_json::from_slice(&fs::read(&card).unwrap()).unwrap();
    value["from_cache"] = serde_json::json!("sk-card-888");
    fs::write(&card, serde_json::to_vec(&value).unwrap()).unwrap();

    let err = lupa::cache::read_cached(&repo.path, &cache.path, &git.facts().unwrap()).unwrap_err();
    assert!(matches!(err, LupaError::CorruptCache(_)));
    assert!(
        !err.to_string().contains("sk-card-888"),
        "el error de la ficha filtro contenido: {err}"
    );
}

#[test]
fn redacted_card_removes_unsafe_evidence_everywhere() {
    let repo = seed_repo();
    let cache = TempRepo::new();
    let git = GitProvider::new(&repo.path).unwrap();
    let clean = build_and_cache(&repo, &git, &cache);
    let dirty = poison_all_evidence_paths(&clean);

    let redacted = dirty.redacted();
    assert_clean_card(&redacted);
}

#[test]
fn rebuilt_card_always_reports_from_cache_false() {
    let repo = seed_repo();
    let cache = TempRepo::new();
    let git = GitProvider::new(&repo.path).unwrap();
    build_and_cache(&repo, &git, &cache);

    let cached = lupa::cache::read_cached(&repo.path, &cache.path, &git.facts().unwrap())
        .unwrap()
        .expect("debe servir la ficha recien guardada");
    assert!(cached.from_cache);

    fs::remove_file(index_path(&repo.path, &cache.path)).unwrap();
    let rebuilt =
        lupa::cache::load_or_build(&repo.path, &git, &cache.path, || Ok(cached.clone())).unwrap();
    assert!(
        !rebuilt.from_cache,
        "un builder que devuelve una ficha cacheada no debe falsificar from_cache"
    );

    let saved: serde_json::Value =
        serde_json::from_slice(&fs::read(card_path(&cache.path, &cached.fingerprint)).unwrap())
            .unwrap();
    assert_eq!(saved["from_cache"], serde_json::json!(false));
}

#[test]
fn index_uses_authoritative_git_facts_not_builder_git() {
    let repo = seed_repo();
    let cache = TempRepo::new();
    let git = GitProvider::new(&repo.path).unwrap();
    let clean = build_and_cache(&repo, &git, &cache);
    let current = git.facts().unwrap();

    let mut forged = clean.clone();
    forged.facts.git.head_full = "ffffffffffffffffffffffffffffffffffffffff".into();
    forged.facts.git.dirty = true;

    fs::remove_file(index_path(&repo.path, &cache.path)).unwrap();
    lupa::cache::load_or_build(&repo.path, &git, &cache.path, || Ok(forged)).unwrap();

    let index = read_index_json(&repo.path, &cache.path);
    assert_eq!(
        index["head_full"],
        serde_json::json!(current.head_full),
        "el indice debe usar el git leido por load_or_build"
    );
    assert_eq!(
        index["dirty"],
        serde_json::json!(current.dirty),
        "el indice debe usar el dirty leido por load_or_build"
    );
}

#[test]
fn unreparable_cache_error_is_propagated_instead_of_rebuilt() {
    let repo = seed_repo();
    let cache = TempRepo::new();
    let git = GitProvider::new(&repo.path).unwrap();
    build_and_cache(&repo, &git, &cache);

    let index = index_path(&repo.path, &cache.path);
    assert!(index.is_file());
    fs::remove_file(&index).unwrap();
    // Un directorio donde debe estar el indice no es reparable con remove_file.
    // No depende de atributos ni permisos especificos del sistema operativo.
    fs::create_dir(&index).unwrap();

    let calls = Cell::new(0);
    let result = lupa::cache::load_or_build(&repo.path, &git, &cache.path, || {
        calls.set(calls.get() + 1);
        lupa::radar::build_card(&repo.path, &git)
    });

    assert!(
        result.is_err(),
        "el error de I/O no debe disfrazarse de miss"
    );
    assert_eq!(
        calls.get(),
        0,
        "no se debe extraer si no se pudo reparar/borrar el indice"
    );
}
