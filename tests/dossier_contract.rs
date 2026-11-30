use lupa::domain::{Claim, EvidenceRef, RadarCard, RepoFacts};
use lupa::dossier::build;

const MAX_CHARS: usize = 12000;
const FILLER: &str =
    "hecho del repositorio con acentos ñ á é y suficiente longitud para ocupar el presupuesto del dossier local sin red de pago";

fn claim_with_secret(index: usize) -> Claim {
    let mut text = format!("Hecho {:03} ñ á é: {}", index, FILLER);
    match index {
        0 => text.push_str(" api_key=sk-test-123"),
        1 => text.push_str(" password=hunter2"),
        2 => text.push_str(" Bearer abc123"),
        3 => text.push_str(" client_secret='abcd 1234'"),
        _ => {}
    }
    Claim {
        text,
        evidence: vec![EvidenceRef {
            path: "README.md".into(),
            line: Some(1),
        }],
    }
}

#[test]
fn dossier_respects_budget_and_redacts_secrets() {
    let claims: Vec<Claim> = (0..120).map(claim_with_secret).collect();
    let fixture_chars: usize = claims
        .iter()
        .map(|claim| claim.text.chars().count() + 20)
        .sum();
    let card = RadarCard {
        repo_id: "/repo/local".into(),
        fingerprint: "0".repeat(64),
        generated_at: "2026-11-30T00:00:00Z".into(),
        from_cache: false,
        facts: RepoFacts {
            languages: claims,
            ..RepoFacts::default()
        },
    };

    let dossier = build(&card, MAX_CHARS);
    let count = dossier.chars().count();

    assert!(
        fixture_chars > MAX_CHARS,
        "la fixture no agota el presupuesto"
    );
    assert_eq!(count, MAX_CHARS, "el dossier debe llenar sin exceder");
    assert!(dossier.contains("README.md:1"), "falta la cita verificable");
    for secret in [
        "sk-test-123",
        "password=hunter2",
        "Bearer abc123",
        "client_secret='abcd 1234'",
        "hunter2",
        "abc123",
        "abcd 1234",
    ] {
        assert!(!dossier.contains(secret), "se filtró: {secret}");
    }
    assert!(
        dossier.contains("[REDACTED]"),
        "no se aplicó la redacción central"
    );
}

#[test]
fn dossier_redacts_injected_citation_paths() {
    let card = RadarCard {
        repo_id: "/repo/local".into(),
        fingerprint: "0".repeat(64),
        generated_at: "2026-11-30T00:00:00Z".into(),
        from_cache: false,
        facts: RepoFacts {
            languages: vec![Claim {
                text: "hecho".into(),
                evidence: vec![EvidenceRef {
                    path: "api_key=sk-inject-999".into(),
                    line: Some(1),
                }],
            }],
            ..RepoFacts::default()
        },
    };

    let dossier = build(&card, MAX_CHARS);
    assert!(!dossier.contains("sk-inject-999"));
    assert!(dossier.contains("[REDACTED]"));
}

#[test]
fn dossier_cuts_between_utf8_characters() {
    let card = RadarCard {
        repo_id: "/repo/local".into(),
        fingerprint: "0".repeat(64),
        generated_at: "2026-11-30T00:00:00Z".into(),
        from_cache: false,
        facts: RepoFacts {
            languages: vec![Claim {
                text: "ññññññ".into(),
                evidence: vec![],
            }],
            ..RepoFacts::default()
        },
    };

    let dossier = build(&card, 15);
    assert_eq!(dossier.chars().count(), 15);
    assert!(dossier.ends_with("ñññññ"));
}

#[test]
fn dossier_does_not_publish_unsafe_citations() {
    let card = RadarCard {
        repo_id: "/repo/local".into(),
        fingerprint: "0".repeat(64),
        generated_at: "2026-11-30T00:00:00Z".into(),
        from_cache: false,
        facts: RepoFacts {
            languages: vec![Claim {
                text: "hecho sin cita válida".into(),
                evidence: vec![
                    EvidenceRef {
                        path: "../../secreto.txt".into(),
                        line: Some(1),
                    },
                    EvidenceRef {
                        path: "README.md".into(),
                        line: Some(0),
                    },
                ],
            }],
            ..RepoFacts::default()
        },
    };

    let dossier = build(&card, MAX_CHARS);
    assert!(!dossier.contains("secreto.txt"));
    assert!(!dossier.contains("README.md:0"));
    assert!(!dossier.contains('['), "no debe quedar corchete de cita");
}
