use crate::errors::Result;
use crate::evidence::hex;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

/// Archivo JSONL dentro de `data_dir`. Append-only: nunca se reescribe salvo
/// la compactacion acotada que describe D-37.
pub const FILE_NAME: &str = "sessions.jsonl";
/// Limites de compactacion (D-37).
pub const MAX_ENTRIES: usize = 10_000;
pub const MAX_BYTES: u64 = 10 * 1024 * 1024;
pub const KEEP_ENTRIES: usize = 1_000;

/// Una entrada del historial. El hash detecta una linea alterada o cortada:
/// si no coincide con el contenido, la entrada se descarta al leer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LedgerEntry {
    pub action: String,
    pub detail: String,
    pub hash: String,
}

fn hash_entry(action: &str, detail: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(action.as_bytes());
    hasher.update(b"\n");
    hasher.update(detail.as_bytes());
    hex(&hasher.finalize())
}

/// Anade una entrada al final del historial. Si el archivo quedo cortado a
/// mitad de una escritura anterior (sin salto final), primero cierra esa linea
/// para que el nuevo registro no quede pegado a un fragmento corrupto.
pub fn append(data_dir: &Path, action: &str, detail: &str) -> Result<LedgerEntry> {
    fs::create_dir_all(data_dir)?;
    let path = data_dir.join(FILE_NAME);
    let entry = LedgerEntry {
        action: action.to_string(),
        detail: detail.to_string(),
        hash: hash_entry(action, detail),
    };
    let line = serde_json::to_string(&entry)?;

    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)?;
    if needs_separator(&path) {
        file.write_all(b"\n")?;
    }
    file.write_all(line.as_bytes())?;
    file.write_all(b"\n")?;
    file.flush()?;
    drop(file);

    compact_if_needed(data_dir, &path)?;
    Ok(entry)
}

/// Lee las entradas validas en orden. Una linea incompleta o con hash que no
/// coincide se ignora; las entradas completas anteriores se conservan.
pub fn read(data_dir: &Path) -> Result<Vec<LedgerEntry>> {
    let bytes = match fs::read(data_dir.join(FILE_NAME)) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    let text = String::from_utf8_lossy(&bytes);
    Ok(text.lines().filter_map(parse_line).collect())
}

fn parse_line(line: &str) -> Option<LedgerEntry> {
    let entry: LedgerEntry = serde_json::from_str(line).ok()?;
    if entry.hash != hash_entry(&entry.action, &entry.detail) {
        return None;
    }
    Some(entry)
}

/// Indica si el ultimo byte no es un salto de linea, es decir, si hay un
/// fragmento sin cerrar que debe separarse antes de anadir.
fn needs_separator(path: &Path) -> bool {
    let Ok(mut file) = fs::File::open(path) else {
        return false;
    };
    let Ok(len) = file.metadata().map(|meta| meta.len()) else {
        return false;
    };
    if len == 0 || file.seek(SeekFrom::End(-1)).is_err() {
        return false;
    }
    let mut last = [0u8; 1];
    match file.read_exact(&mut last) {
        Ok(()) => last[0] != b'\n',
        Err(_) => false,
    }
}

/// Compacta solo al superar los topes de D-37: conserva las ultimas entradas
/// validas y escribe el archivo de forma atomica.
fn compact_if_needed(data_dir: &Path, path: &Path) -> Result<()> {
    let bytes = fs::metadata(path).map(|meta| meta.len()).unwrap_or(0);
    if bytes > MAX_BYTES {
        return compact(data_dir, path);
    }
    if read(data_dir)?.len() > MAX_ENTRIES {
        return compact(data_dir, path);
    }
    Ok(())
}

fn compact(data_dir: &Path, path: &Path) -> Result<()> {
    let mut entries = read(data_dir)?;
    let keep = entries.split_off(entries.len().saturating_sub(KEEP_ENTRIES));
    let mut out = String::new();
    for entry in keep {
        out.push_str(&serde_json::to_string(&entry)?);
        out.push('\n');
    }
    crate::cache_guard::write_atomic(path, out.as_bytes())
}
