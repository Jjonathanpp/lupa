mod support;

use lupa::domain::GitFacts;
use lupa::facts::FactExtractor;
use support::TempRepo;

#[test]
fn walk_outputs_are_sorted_and_truncation_is_stable() {
    let files_repo = TempRepo::new();
    for name in ["a.txt", "Z.txt", "B.txt"] {
        files_repo.write(name, "x\n");
    }
    assert_eq!(
        lupa::facts::files(&files_repo.path, 4, 2).unwrap(),
        vec!["B.txt".to_string(), "Z.txt".to_string()]
    );

    let struct_repo = TempRepo::new();
    for dir in ["a_dir", "Z_dir", "B_dir"] {
        std::fs::create_dir_all(struct_repo.path.join(dir)).unwrap();
    }
    for name in ["a.rs", "Z.rs", "B.rs"] {
        struct_repo.write(name, "x\n");
    }
    let facts = FactExtractor::new(&struct_repo.path)
        .extract(&GitFacts::default())
        .unwrap();
    let folders: Vec<&str> = facts.folder_map.iter().map(|n| n.path.as_str()).collect();
    assert_eq!(folders, vec!["B_dir", "Z_dir", "a_dir"]);
    let keys: Vec<&str> = facts.key_files.iter().map(|c| c.text.as_str()).collect();
    assert_eq!(keys, vec!["B.rs", "Z.rs", "a.rs"]);
}

#[test]
fn npm_start_default_requires_package_json_start_script() {
    let without = TempRepo::new();
    without.write("package.json", "{\n  \"name\": \"no-script\"\n}\n");
    let facts = FactExtractor::new(&without.path)
        .extract(&GitFacts::default())
        .unwrap();
    assert!(!facts.start_commands.iter().any(|c| c.text == "npm start"));

    let with = TempRepo::new();
    with.write(
        "package.json",
        "{\n  \"name\": \"with-script\",\n  \"scripts\": { \"start\": \"node index.js\" }\n}\n",
    );
    let facts = FactExtractor::new(&with.path)
        .extract(&GitFacts::default())
        .unwrap();
    assert!(facts.start_commands.iter().any(|c| {
        c.text == "npm start"
            && c.evidence
                .iter()
                .any(|e| e.path == "package.json" && e.line == Some(1))
    }));
}

#[test]
fn extract_discards_claims_with_invalid_citations() {
    let repo = TempRepo::new();
    repo.write("empty.txt", "");
    repo.write(".github/workflows/ci.yml", "");
    let facts = FactExtractor::new(&repo.path)
        .extract(&GitFacts::default())
        .unwrap();

    let claims: Vec<&lupa::domain::Claim> = facts
        .languages
        .iter()
        .chain(facts.license.iter())
        .chain(facts.entry_points.iter())
        .chain(facts.start_commands.iter())
        .chain(facts.tests_detected.iter())
        .chain(facts.ci_detected.iter())
        .chain(facts.key_files.iter())
        .collect();

    for item in claims {
        assert!(
            !item.evidence.is_empty(),
            "claim sin evidencia: {}",
            item.text
        );
        for evidence in &item.evidence {
            assert!(
                lupa::evidence::is_safe(&repo.path, &evidence.path),
                "ruta insegura: {}",
                evidence.path
            );
            let text = std::fs::read_to_string(repo.path.join(&evidence.path))
                .expect("la cita debe existir");
            if let Some(line) = evidence.line {
                assert!(
                    text.lines().count() >= line as usize,
                    "línea inexistente {}:{}",
                    evidence.path,
                    line
                );
            }
        }
    }
}

#[test]
fn empty_manifest_does_not_keep_an_invalid_line_reference() {
    let repo = TempRepo::new();
    support::init_git(&repo.path);
    repo.write("Cargo.toml", "");
    support::commit_all(&repo.path, "init");

    let git = lupa::git::GitProvider::new(&repo.path).unwrap();
    let card = lupa::radar::build_card(&repo.path, &git).unwrap();
    let invalid = card.facts.manifests.iter().find(|item| {
        let text = std::fs::read_to_string(repo.path.join(&item.path)).unwrap_or_default();
        item.line as usize > text.lines().count()
    });
    assert!(invalid.is_none(), "cita de manifest invalida: {invalid:?}");
}

#[test]
fn package_json_license_is_detected_with_its_line() {
    let repo = TempRepo::new();
    repo.write(
        "package.json",
        "{\n  \"name\": \"demo\",\n  \"license\": \"MIT\"\n}\n",
    );
    let facts = FactExtractor::new(&repo.path)
        .extract(&GitFacts::default())
        .unwrap();
    let license = facts
        .license
        .expect("debe detectar la licencia del manifest");
    assert_eq!(license.text, "MIT");
    assert!(
        license
            .evidence
            .iter()
            .any(|item| item.path == "package.json" && item.line == Some(3)),
        "cita incorrecta: {:?}",
        license.evidence
    );
}

#[test]
fn non_utf8_lockfile_is_still_reported_as_manifest_info() {
    let repo = TempRepo::new();
    repo.write(
        "Cargo.toml",
        "[package]\nname = \"tmp\"\nversion = \"0.1.0\"\n",
    );
    std::fs::write(repo.path.join("Cargo.lock"), [0xff, 0xfe]).unwrap();
    let facts = FactExtractor::new(&repo.path)
        .extract(&GitFacts::default())
        .unwrap();
    assert!(
        facts
            .manifests
            .iter()
            .any(|item| item.path == "Cargo.lock" && item.kind == "lockfile"),
        "manifiestos: {:?}",
        facts.manifests
    );
}
