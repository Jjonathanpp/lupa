use lupa::domain::{Claim, EvidenceRef};
use lupa::strict::validate;
use std::fs;

#[test]
fn strict_validator_converts_unsupported_claim_to_unknown() {
    let dir = std::env::temp_dir().join(format!("lupa-strict-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("README.md"), "linea 1\nlinea 2\n").unwrap();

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

    assert_eq!(out[0], valid, "conserva la cita válida");
    assert_eq!(out[1].text, "no lo sé", "convierte afirmación sin cita");
    assert_eq!(out[2].text, "no lo sé", "convierte cita con traversal");
    assert_eq!(out[3].text, "no lo sé", "convierte línea inexistente");
    assert_eq!(out[4], ya_convertido, "no altera el texto ya convertido");

    fs::remove_dir_all(&dir).ok();
}
