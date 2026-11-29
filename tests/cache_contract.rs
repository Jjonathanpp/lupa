mod support;

use lupa::fingerprint::compute_fingerprint;
use lupa::git::GitProvider;
use std::cell::Cell;
use support::{commit_all, init_git, TempRepo};

fn seed_repo() -> TempRepo {
    let repo = TempRepo::new();
    init_git(&repo.path);
    repo.write(
        "Cargo.toml",
        "[package]\nname = \"tmp\"\nversion = \"0.1.0\"\nlicense = \"MIT\"\n",
    );
    repo.write("README.md", "# demo\n\ncargo run\n");
    commit_all(&repo.path, "init");
    repo
}

#[test]
fn second_visit_uses_cache_without_reextracting() {
    let repo = seed_repo();
    let cache = TempRepo::new();
    let git = GitProvider::new(&repo.path).unwrap();

    let first_calls = Cell::new(0);
    let first = lupa::cache::load_or_build(&repo.path, &git, &cache.path, || {
        first_calls.set(first_calls.get() + 1);
        lupa::radar::build_card(&repo.path, &git)
    })
    .unwrap();
    assert_eq!(first_calls.get(), 1);
    assert!(!first.from_cache);

    let cached_file = cache
        .path
        .join("cache")
        .join("radar")
        .join(format!("{}.json", first.fingerprint));
    assert!(cached_file.is_file(), "no se guardo la ficha cacheada");

    let second_calls = Cell::new(0);
    let second = lupa::cache::load_or_build(&repo.path, &git, &cache.path, || {
        second_calls.set(second_calls.get() + 1);
        lupa::radar::build_card(&repo.path, &git)
    })
    .unwrap();
    assert_eq!(second_calls.get(), 0, "la segunda visita no debe extraer");
    assert!(second.from_cache);
    assert_eq!(second.fingerprint, first.fingerprint);
    assert_eq!(second.repo_id, first.repo_id);
}

#[test]
fn fingerprint_changes_when_readme_content_changes_without_commit() {
    let repo = seed_repo();
    let git = GitProvider::new(&repo.path).unwrap();
    let head = git.head_full().unwrap();

    let before_facts = lupa::facts::FactExtractor::new(&repo.path)
        .extract(&git.facts().unwrap())
        .unwrap();
    let before = compute_fingerprint(&repo.path, &before_facts, &head, false).unwrap();

    // Sin commit: el HEAD sigue siendo el mismo; solo cambia el contenido.
    repo.write("README.md", "# demo\n\ncargo test\n");
    let after_facts = lupa::facts::FactExtractor::new(&repo.path)
        .extract(&git.facts().unwrap())
        .unwrap();
    let after = compute_fingerprint(&repo.path, &after_facts, &head, false).unwrap();

    assert_ne!(
        before, after,
        "el contenido del README debe cambiar la huella"
    );
}

#[test]
fn corrupt_cache_is_rebuilt_without_failing() {
    let repo = seed_repo();
    let cache = TempRepo::new();
    let git = GitProvider::new(&repo.path).unwrap();

    let first = lupa::cache::load_or_build(&repo.path, &git, &cache.path, || {
        lupa::radar::build_card(&repo.path, &git)
    })
    .unwrap();
    let cached_file = cache
        .path
        .join("cache")
        .join("radar")
        .join(format!("{}.json", first.fingerprint));
    std::fs::write(&cached_file, "no-es-json").unwrap();

    let calls = Cell::new(0);
    let rebuilt = lupa::cache::load_or_build(&repo.path, &git, &cache.path, || {
        calls.set(calls.get() + 1);
        lupa::radar::build_card(&repo.path, &git)
    })
    .unwrap();
    assert_eq!(calls.get(), 1, "la caché corrupta debe recalcularse");
    assert!(!rebuilt.from_cache);
    assert!(std::fs::read_to_string(&cached_file)
        .unwrap()
        .contains("fingerprint"));
}
