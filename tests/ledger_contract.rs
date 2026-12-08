mod support;
use lupa::ledger::{append, read, FILE_NAME};
use std::io::Write;
use support::TempRepo;

#[test]
fn ledger_append_survives_partial_write() {
    let dir = TempRepo::new();
    let first = append(&dir.path, "review", "diff base..HEAD").unwrap();
    let second = append(&dir.path, "explain", "dossier v2").unwrap();

    assert!(!first.hash.is_empty(), "cada entrada lleva hash");
    assert!(!second.hash.is_empty(), "cada entrada lleva hash");

    // Simula un corte a mitad de escritura: fragmento JSON sin salto final.
    let path = dir.path.join(FILE_NAME);
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .open(&path)
        .unwrap();
    file.write_all(b"{\"action\":\"review\",\"detail\":\"a medias")
        .unwrap();
    file.flush().unwrap();

    // Las entradas completas anteriores se conservan y el fragmento no rompe.
    let entries = read(&dir.path).unwrap();
    assert_eq!(entries.len(), 2, "entries: {entries:?}");
    assert_eq!(entries[0].action, "review");
    assert_eq!(entries[0].detail, "diff base..HEAD");
    assert_eq!(entries[0], first);
    assert_eq!(entries[1], second);

    // Append-only: el archivo conserva la primera linea intacta al anadir.
    append(&dir.path, "checks", "sin hallazgos").unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.starts_with("{\"action\":\"review\""), "texto: {text}");
    assert_eq!(read(&dir.path).unwrap().len(), 3);
}
