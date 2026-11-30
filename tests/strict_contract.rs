use lupa::domain::{Claim, EvidenceRef};
use lupa::strict::{validate, UNKNOWN};
use std::fs;

#[test]
fn strict_validator_converts_unsupported_claim_to_unknown() {
    let dir = write_repo("main", "Hecho con cita\nlinea 2");

    let valid = Claim {
        text: "Hecho con cita".into(),
        evidence: vec![EvidenceRef {
            path: "README.md".into(),
            line: Some(1),
        }],
    };
    let sin_cita = Claim {
        text: "Afirmación inventada".into(),
        evidence: vec![],
    };
    let cita_mala = Claim {
        text: "Cita con traversal".into(),
        evidence: vec![EvidenceRef {
            path: "../secreto.txt".into(),
            line: Some(1),
        }],
    };
    let linea_inexistente = Claim {
        text: "Cita con línea inexistente".into(),
        evidence: vec![EvidenceRef {
            path: "README.md".into(),
            line: Some(99),
        }],
    };
    let ya_convertido = Claim {
        text: "no lo sé".into(),
        evidence: vec![],
    };

    let entries = [
        valid.clone(),
        sin_cita,
        cita_mala,
        linea_inexistente,
        ya_convertido.clone(),
    ];
    let out = validate(&dir, &entries);

    assert_eq!(out.len(), entries.len(), "no debe caer ninguna entrada");
    assert_eq!(out[0], valid, "conserva la cita válida");
    assert_eq!(out[1].text, UNKNOWN, "convierte afirmación sin cita");
    assert_eq!(out[2].text, UNKNOWN, "convierte cita con traversal");
    assert_eq!(out[3].text, UNKNOWN, "convierte línea inexistente");
    assert_eq!(out[4], ya_convertido, "no altera el texto ya convertido");

    fs::remove_dir_all(&dir).ok();
}

fn write_repo(name: &str, line: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("lupa-strict-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("README.md"), format!("{line}\n")).unwrap();
    dir
}

fn write_folder(name: &str, folder: &str) -> std::path::PathBuf {
    let dir = write_repo(name, "linea generic");
    fs::create_dir_all(dir.join(folder)).unwrap();
    dir
}

#[test]
fn strict_validator_rejects_text_not_supported_by_cited_line() {
    let dir = write_repo("support", "lenguaje Rust detectado en el repositorio");
    let invented = Claim {
        text: "El sistema usa microservicios en Kubernetes".into(),
        evidence: vec![EvidenceRef {
            path: "README.md".into(),
            line: Some(1),
        }],
    };
    let supported = Claim {
        text: "El lenguaje detectado es Rust".into(),
        evidence: vec![EvidenceRef {
            path: "README.md".into(),
            line: Some(1),
        }],
    };

    let out = validate(&dir, &[invented, supported]);
    assert_eq!(
        out[0].text, UNKNOWN,
        "la cita no respalda el texto inventado"
    );
    assert_eq!(out[1].text, "El lenguaje detectado es Rust");

    fs::remove_dir_all(&dir).ok();
}

#[test]
fn strict_validator_redacts_supported_claim_text() {
    let dir = write_repo("redact", "Hecho con cita verificable");
    let claim = Claim {
        text: "Hecho password=abc123 con cita".into(),
        evidence: vec![EvidenceRef {
            path: "README.md".into(),
            line: Some(1),
        }],
    };

    let out = validate(&dir, &[claim]);
    assert!(!out[0].text.contains("abc123"));
    assert!(out[0].text.contains("[REDACTED]"));
    assert_eq!(out[0].evidence[0].path, "README.md");

    fs::remove_dir_all(&dir).ok();
}

#[test]
fn strict_validator_accepts_directory_citation_without_line() {
    let dir = write_folder("folder", "modulos");
    let claim = Claim {
        text: "Hay modulos en el repositorio".into(),
        evidence: vec![EvidenceRef {
            path: "modulos".into(),
            line: None,
        }],
    };

    let out = validate(&dir, std::slice::from_ref(&claim));
    assert_eq!(out[0], claim, "D-17 permite citas de directorio sin línea");

    fs::remove_dir_all(&dir).ok();
}
