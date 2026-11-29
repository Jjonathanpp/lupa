# Memoria del proyecto — lupa

Este archivo existe para que una futura sesion pueda retomar sin repetir el contexto.

## Que es

Herramienta local en Rust para entender repos desconocidos (Radar) y revisar cambios (Lupa).
IA local con Ollama, modo estricto con citas, sin frontend, sin auto-fix.

## Estado al 2026-11-29

- Repo local `C:/Users/jonat/Documents/rust/lupa` en rama `main`, con `origin = https://github.com/Jjonathanpp/lupa.git`. Commits locales; sin push.
- `Cargo.toml`, biblioteca `lupa` y `main.rs` con panel por líneas. Radar determinista implementado: dominio, extractores, GitProvider, huella, `build_card`, caché por huella y panel `[1][2][3][q][r]`.
- Repo demo fijo en `C:/Users/jonat/Documents/rust/lupa-demo`, rama `feature`, 2 commits.
- `cargo test --all-targets`: 48 passed, 0 failed. `cargo fmt --all --check` aplicado. `cargo clippy --all-targets -- -D warnings`: exit 0.
- Ultimos commits: `1f71153`/`76c2f90` panel del hito 1; `69ca22f`/`4177b8d` cache de Radar; `9750ec8`/`d09fa65` `git.com` y `repo_id` canonico. Antes `ad17fa4`/`ed84d38` Bearer con comillas, `51ece04`/`5f885f3` refs, `03bca5c`/`5763a0c` status bytes y `6cc076b`/`d78fa45` licencia JSON y lockfile.
- Seguridad cerrada: git se resuelve a ruta absoluta desde PATH sin el directorio actual; redaccion central en claims, riesgos, rama y subject; refs invalidas sin eco; status como bytes; citas de manifest con linea inexistente se descartan. La re-revision de `8c65cbe` confirmo el cierre del HIGH previo; los hallazgos LOW se cerraron en `d09fa65`. La caché valida indice, HEAD y `dirty` antes de servir una ficha.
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

S-006 está cerrado en verde (`1f71153`/`76c2f90`): panel por lineas con
[1][2][3][q][r], mensajes de no disponible y sin IA ni cambios en el repo.
El siguiente paso es el hardening de la caché senalado por las revisiones:
nombre de ficha validado, huella recalculada al servir, identidad del repo y
git facts completos, redaccion en la frontera y errores de I/O no silenciados.

## Convenciones

- Español en documentacion y respuestas.
- Comandos en PowerShell, rutas con `/` en los documentos.
- Un commit por etapa TDD: test, fix, refactor.
- Antes de commit: fmt, clippy, tests, cobertura y revision de seguridad.