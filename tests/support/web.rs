use super::{commit_all, init_git, TempRepo};
use std::io::{BufRead, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

pub struct RunningServer {
    child: Child,
    pub port: u16,
}

impl Drop for RunningServer {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Arranca el servidor web real en un puerto libre y espera la línea de
/// "listening on" drenando stdout en un hilo para no bloquear la tubería.
pub fn start_server(repo: &Path, data_dir: &Path) -> RunningServer {
    start_server_in(repo, data_dir, None)
}

/// Variante que fija el directorio de trabajo del proceso servidor.
pub fn start_server_in(repo: &Path, data_dir: &Path, cwd: Option<&Path>) -> RunningServer {
    let mut command = Command::new(env!("CARGO_BIN_EXE_lupa"));
    if let Some(dir) = cwd {
        command.current_dir(dir);
    }
    let mut child = command
        .args([
            "--repo",
            repo.to_str().unwrap(),
            "--serve",
            "--port",
            "0",
            "--data-dir",
            data_dir.to_str().unwrap(),
        ])
        .env_remove("LUPA_FREELLMAPI_KEY")
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let stdout = child.stdout.take().unwrap();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut reader = std::io::BufReader::new(stdout);
        let mut line = String::new();
        if reader.read_line(&mut line).is_ok() && line.starts_with("listening on 127.0.0.1:") {
            let _ = tx.send(line.trim().to_string());
        }
        let mut sink = String::new();
        while reader.read_line(&mut sink).is_ok_and(|n| n > 0) {
            sink.clear();
        }
    });
    let listening = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("el servidor no anunció el puerto");
    let port = listening
        .trim_start_matches("listening on 127.0.0.1:")
        .trim()
        .parse::<u16>()
        .unwrap_or_else(|_| panic!("servidor sin puerto: {listening}"));
    RunningServer { child, port }
}

pub fn http_raw(port: u16, payload: &[u8]) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    stream
        .set_write_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    stream.write_all(payload).unwrap();
    let _ = stream.shutdown(Shutdown::Write);
    let mut bytes = Vec::new();
    stream.read_to_end(&mut bytes).unwrap();
    String::from_utf8_lossy(&bytes).into_owned()
}

pub fn get(port: u16, target: &str) -> String {
    let payload = format!("GET {target} HTTP/1.1\r\nHost: localhost\r\n\r\n");
    http_raw(port, payload.as_bytes())
}

pub fn post_form(port: u16, target: &str, body: &str) -> String {
    let payload = format!(
        "POST {target} HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/x-www-form-urlencoded\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    );
    http_raw(port, payload.as_bytes())
}

pub fn post_json(port: u16, target: &str, value: serde_json::Value) -> String {
    let body = serde_json::to_string(&value).unwrap();
    let payload = format!(
        "POST {target} HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    );
    http_raw(port, payload.as_bytes())
}

pub fn body(response: &str) -> &str {
    response
        .split_once("\r\n\r\n")
        .map(|(_, rest)| rest)
        .unwrap_or("")
}

pub fn hidden_value(page: &str, name: &str) -> String {
    let needle = format!("name=\"{name}\" value=\"");
    page.split(&needle)
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .unwrap_or_else(|| panic!("falta el campo oculto {name}"))
        .to_string()
}

pub fn seed_demo_repo() -> TempRepo {
    let repo = TempRepo::new();
    init_git(&repo.path);
    repo.write(
        "Cargo.toml",
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nlicense = \"MIT\"\n",
    );
    repo.write("README.md", "# demo\n\ncargo run\n");
    commit_all(&repo.path, "init");
    repo
}
