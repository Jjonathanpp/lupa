use lupa::doctor::{run_doctor, DoctorProbes};

struct Fake {
    git: bool,
    server: bool,
    key: bool,
}

impl DoctorProbes for Fake {
    fn git(&self) -> Result<(), String> {
        if self.git {
            Ok(())
        } else {
            Err("repo inválido".to_string())
        }
    }
    fn freellmapi_reachable(&self) -> bool {
        self.server
    }
    fn api_key_present(&self) -> bool {
        self.key
    }
}

fn doctor(git: bool, server: bool, key: bool) -> (i32, String) {
    let mut out = Vec::new();
    let code = run_doctor(&Fake { git, server, key }, &mut out).unwrap();
    (code, String::from_utf8(out).unwrap())
}

#[test]
fn doctor_passes_when_git_server_and_key_are_ready() {
    let (code, out) = doctor(true, true, true);
    assert_eq!(code, 0, "{out}");
    assert_eq!(out.matches("[ok]").count(), 3, "{out}");
    assert!(!out.contains("[falta]"), "{out}");
}

#[test]
fn doctor_explains_how_to_fix_each_missing_piece() {
    let (code, out) = doctor(false, false, false);
    assert_eq!(code, 1);
    assert_eq!(out.matches("[falta]").count(), 3, "{out}");
    assert!(
        out.contains("repo inválido"),
        "muestra el motivo de git: {out}"
    );
    assert!(
        out.contains("abrí la app FreeLLMAPI"),
        "pista del servidor: {out}"
    );
    assert!(
        out.contains("LUPA_FREELLMAPI_KEY"),
        "pista de la clave: {out}"
    );
}

#[test]
fn doctor_fails_if_only_the_ai_is_missing() {
    let (code, out) = doctor(true, false, true);
    assert_eq!(code, 1, "{out}");
    assert_eq!(out.matches("[ok]").count(), 2, "{out}");
}
