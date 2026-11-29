# Memoria del proyecto — lupa

Este archivo existe para que una futura sesion pueda retomar sin repetir el contexto.

## Que es

Herramienta local en Rust para entender repos desconocidos (Radar) y revisar cambios (Lupa).
IA local con Ollama, modo estricto con citas, sin frontend, sin auto-fix.

## Estado al 2026-11-29

- Repo local `C:/Users/jonat/Documents/rust/lupa` en rama `main`, con `origin = https://github.com/Jjonathanpp/lupa.git`. Commits locales; sin push.
- `Cargo.toml`, biblioteca `lupa` y stub de `main.rs` presentes. Radar determinista implementado: dominio, extractores, GitProvider, huella y `build_card`.
- Repo demo fijo en `C:/Users/jonat/Documents/rust/lupa-demo`, rama `feature`, 2 commits.
- `cargo test --all-targets`: 29 passed, 0 failed. `cargo fmt --all` aplicado. `cargo clippy --all-targets -- -D warnings`: exit 0.
- Ultimos commits: `0cfa8a9` RED y `0684c79` GREEN del fix de Bearer aislado; antes `31c7c6e`, `132a282`, `d1ed2b5` y `be19cb1`.
- Seguridad cerrada: git se resuelve a ruta absoluta desde PATH sin el directorio actual; redaccion central en claims, riesgos, rama y subject; citas de manifest con linea inexistente se descartan.
- `cargo llvm-cov` y `cargo audit` no estan instalados: cobertura NO MEDIDA y auditoria NO EJECUTADA.
- Blueprint del planner volcado en `docs/plan.md`; MVP y backlog definidos en `docs/mvp.md` y `docs/backlog.md`.

## Decisiones fijas

1. Ollama local, sin proveedores remotos.
2. IA solo lectura/opinion; nunca escribe, commit ni push.
3. Radar determinista funciona sin IA.
4. Cada afirmacion de la IA cita un archivo o pasa a «no lo sé».
5. Backend puro; sin diseno frontend (ADR 0005).
6. Git via CLI, refs validados, sin shell.
7. TDD con evidencia RED/GREEN en `docs/tdd-evidence.md`.

## Proximo paso exacto

La re-revision de seguridad encontro un HIGH de Bearer aislado y ya esta cerrado en `0684c79`; queda pendiente la re-revision de Rust. Despues ejecutar el Ciclo TDD #2 de `docs/tasks.md`: tests de cache
`second_visit_uses_cache_without_reextracting` y
`fingerprint_changes_when_readme_content_changes_without_commit`, ROJO primero
y caché en `<data_dir>/cache/radar/<fingerprint>.json`. Después, panel por
lineas con [1][2][3][q][r] y mensajes de no disponible.

## Convenciones

- Español en documentacion y respuestas.
- Comandos en PowerShell, rutas con `/` en los documentos.
- Un commit por etapa TDD: test, fix, refactor.
- Antes de commit: fmt, clippy, tests, cobertura y revision de seguridad.