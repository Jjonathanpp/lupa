# Memoria del proyecto — lupa

Este archivo existe para que una futura sesion pueda retomar sin repetir el contexto.

## Que es

Herramienta local en Rust para entender repos desconocidos (Radar) y revisar cambios (Lupa).
IA opcional vía FreeLLMAPI en loopback (`127.0.0.1:31415`), modo estricto con citas, con web local SPA React + Vite embebida en el binario (API JSON en loopback, ADR 0006), TUI ratatui y panel de terminal; sin auto-fix.

## Estado al 2026-12-18

- Rama de trabajo `chore/web-embed-ci-hardening`; el árbol incluye el refactor por capas (`a844e6d`) y el frontend por features (`a712486`), más los cambios de SPA embebida, TUI, tests de cobertura, CI y documentación. `main`/`origin/main` siguen en `870758a` hasta el merge del PR.
- Backend por capas: `src/domain` (modelos puros y errores), `src/application` (casos de uso), `src/infrastructure` (git, facts, evidence, fingerprint, redaction, cache_guard, explanation_cache, ledger, llm, repo), `src/interfaces` (`cli`, `panel`, `tui`, `web`). `src/lib.rs` declara las capas y mantiene re-exports de compatibilidad.
- Web: SPA React 18 + TypeScript + Vite 8 compilada a `src/interfaces/web/static` y embebida por `build.rs`; el frontend vive en `frontend/src/{app,shared,features/{radar,history,summary,explain}}` con Vitest + Testing Library (5 archivos, 13 tests). API JSON: `GET /api/health`, `GET /api/radar`, `GET /api/history`, `GET /api/explain` (vista previa), `POST /api/explain` (consentimiento + token/huella; 409 si el repo cambió) y `POST /api/summary`. CSP estricta de la SPA, solo recursos locales; Host allowlist y bind en `127.0.0.1`.
- TUI ratatui implementada (`lupa tui --repo RUTA [--data-dir RUTA]`): menú [1]..[9], [h] ayuda, [s] ajustes, [q]/Esc/Ctrl+q salir, refrescos y edición de refs; vista previa de explicación y consentimiento. Se añadieron tests de caracterización con `TestBackend` y tests in-process de la API en `server.rs`.
- CLI: `radar`, `doctor`, `commits`, `compare`, `diff`, `checks`, `review`, `export`, `history`, `tui`; ayuda por subcomando con `lupa help <subcomando>`. Se eliminó la dependencia `clap` no usada.
- Documentación: `README.md` reescrito (badges, arquitectura, API, demo, CI, problemas comunes); ADR 0006 actualizado con la decisión SPA/API; `docs/backlog.md`, `docs/tdd-evidence.md` y `VERIFICATION_REPORT.md` actualizados.
- Verificación 2026-12-18: `cargo fmt --all -- --check` OK; `cargo clippy --all-targets -- -D warnings` OK; `cargo test --all-targets` OK (todos los bloques en verde, 0 fallos); cobertura `cargo llvm-cov --all-targets --summary-only` = 87,46 % líneas, 89,40 % funciones, 86,43 % regiones; `cargo audit` exit 0 con 3 avisos permitidos (sin vulnerabilidades); frontend lint/typecheck/test/build/audit OK. CI: `.github/workflows/ci.yml` (backend en `windows-latest`, frontend en `ubuntu-latest`). PR y merge a `main` en curso.
- Límites: 3 avisos de `cargo audit` en dependencias transitivas de `ratatui 0.28` (`paste` unmaintained; `lru 0.12.5` con dos avisos `unsound`); la ventana TOCTOU local sigue aceptada; el umbral de cobertura se mide con `--all-targets` (incluye tests en `src/`); la IA sigue siendo opcional y solo vía FreeLLMAPI loopback con consentimiento explícito.

## Estado al 2026-12-15

- Rama `fix/explain-prompt-task` (5 commits por delante de `origin/main` en `870758a`); los cambios de la web multipágina, CLI export/history y ledger quedan sin commit en el árbol de trabajo. No se hizo push.
- Web local sin JS: `GET /` (Radar), `GET /historial`, `GET /resumen?from=..&to=..`, `GET /explicar` (vista previa del dossier) y `POST /explicar` (consentimiento + token/huella; 409 si el repo cambió). CSP: `default-src 'none'; style-src 'unsafe-inline'; form-action 'self'; base-uri 'none'; frame-ancestors 'none'`.
- El historial muestra el ledger más reciente primero, redactado; el resumen usa `src/summary.rs` y registra `export`; la explicación validada registra `explain`. El usuario debe marcar la casilla de consentimiento en `/explicar`; nunca se envía sin ella.
- CLI: `lupa export --repo .. --from .. --to ..` imprime el resumen PR determinista y registra `export`; `lupa history --repo ..` lista `[acción] detalle` más reciente primero. Ambos aceptan `--data-dir`. `--explain --yes` y el panel también registran `explain`.
- Verificación 2026-12-15: `cargo test --all-targets` → exit 0, 239 passed / 0 failed en 47 bloques; `cargo fmt --all -- --check` y `cargo clippy --all-targets -- -D warnings` → exit 0; `git diff --check` → exit 0 (avisos LF/CRLF). Contratos web: `web_contract` 26, `web_pages_contract` 7, `web_view_contract` 6; CLI: `cli_export_history_contract` 4.
- Documentación: ADR 0006, README, backlog (S-027), tdd-evidence y VERIFICATION_REPORT actualizados. S-020 sigue Pendiente: `cargo llvm-cov`, `cargo audit` y `gh` no están instalados; cobertura, auditoría y PR NO EJECUTADOS.

## Estado al 2026-12-08 (histórico)

- Hitos 1 a 6 publicados en `origin/main`; el último commit de código es `d35022c`.
- Migración de Ollama a FreeLLMAPI en `e2c4fbf`. Hito 3 en `f9cec51` (`commits`, `compare`, `diff`); hito 4 en `15d1891` (`checks`); hito 5 en `f73255d` (`review_diff`) y su subcomando en `4c219b8`; hito 6 en `1f53478` (`ledger` y `export`). Todo publicado.
- La CLI expone `radar`, `doctor`, `commits`, `compare`, `diff`, `checks` y `review`; el panel ejecuta [1][2][3]; la TUI con ratatui no está implementada.
- Demo real contra este repo: `lupa commits|compare|diff|checks|review --repo .` → exit 0; sin `--yes`, `review` avisa `IA: revisión IA omitida; solo hallazgos deterministas`.
- Última verificación tras el fix del parser de diff (S-022): `cargo test --all-targets` → 40 bloques ok, 0 failed; `cargo fmt --all --check` y `cargo clippy --all-targets -- -D warnings` → exit 0.
- S-022 corrige que una línea agregada que empieza con `++`/`+++` se descartara como cabecera; el parser ahora distingue cabeceras por posición y por número de línea. Evidencia en `docs/tdd-evidence.md`.
- S-019 cierra con `tests/readme_contract.rs` en verde: README con demo de los cinco subcomandos y evidencia de los hitos 3 a 6 en `docs/tdd-evidence.md`.
- S-020 sigue `Pendiente`: `cargo llvm-cov`, `cargo audit` y `gh` no están instalados. Cobertura, auditoría y PR siguen NO EJECUTADOS; no se declara 80 %.

## Estado al 2026-11-29 (histórico)

- Repo local `C:/Users/jonat/Documents/rust/lupa` en rama `main`, con `origin = https://github.com/Jjonathanpp/lupa.git`. Historial en `main` con `origin` configurado.
- `Cargo.toml`, biblioteca `lupa` y `main.rs` con panel por líneas. Radar determinista implementado: dominio, extractores, GitProvider, huella, `build_card`, caché por huella y panel `[1][2][3][q][r]`.
- Repo demo fijo en `C:/Users/jonat/Documents/rust/lupa-demo`, rama `feature`, 2 commits.
- `cargo test --all-targets`: 64 passed, 0 failed. `cargo fmt --all` aplicado y `cargo fmt --all --check` verificado. `cargo clippy --all-targets -- -D warnings`: exit 0.
- Ultimos commits: `0d12552` correccion de UTF-8 en docs; `4c69af3` alineacion de decisiones con el codigo; `5cffb39` cierre de evidencia del hito 1; `e8d5baf` refactor de identidad en `src/repo.rs`; `69308d7`/`6c9bb16` propagacion de I/O; `0b1bbc9`/`8067e40` regresiones de la re-revision de cache; `c6f00cd`/`fd8748b` hardening de cache; `397103e` documentacion del panel; `1f71153`/`76c2f90` panel del hito 1; `69ca22f`/`4177b8d` cache de Radar; `9750ec8`/`d09fa65` `git.com` y `repo_id` canonico. Antes `ad17fa4`/`ed84d38` Bearer con comillas, `51ece04`/`5f885f3` refs, `03bca5c`/`5763a0c` status bytes y `6cc076b`/`d78fa45` licencia JSON y lockfile.
- Seguridad cerrada: git se resuelve a ruta absoluta desde PATH sin el directorio actual; redaccion central en claims, riesgos, rama y subject; refs invalidas sin eco; status como bytes; citas de manifest con linea inexistente se descartan. La re-revision de `8c65cbe` confirmo el cierre del HIGH previo; los hallazgos LOW se cerraron en `d09fa65`. La caché valida fingerprint confinado, repo_id, GitFacts completos, huella recalculada y redaccion antes de servir una ficha; los errores de I/O se propagan. `redacted()` sanea tambien Claim.evidence, RiskFacts.evidence y ManifestInfo.path; `from_cache` se fuerza a false al reconstruir y el indice usa los GitFacts leidos por `load_or_build`. La extraccion y la huella fallan si no pueden leer; los mensajes no ecoan rutas.
- `cargo llvm-cov` y `cargo audit` no estan instalados: cobertura NO MEDIDA y auditoria NO EJECUTADA.
- Blueprint del planner volcado en `docs/plan.md`; MVP y backlog definidos en `docs/mvp.md` y `docs/backlog.md`.

## Decisiones fijas

1. FreeLLMAPI en loopback (`127.0.0.1:31415`) con modelo `auto`; sin APIs de pago propias. FreeLLMAPI enruta el dossier a proveedores gratuitos de terceros: el contenido seleccionado sale de la máquina.
2. IA solo lectura/opinion; nunca escribe, commit ni push.
3. Radar determinista funciona sin IA.
4. Cada afirmacion de la IA cita un archivo o pasa a «no lo sé».
5. Backend puro con web local sin JS; ADR 0006 supera ADR 0005 solo en la capa de presentación.
6. Git via CLI, refs validados, sin shell.
7. TDD con evidencia RED/GREEN en `docs/tdd-evidence.md`.

## Proximo paso exacto

El bloque actual (web multipágina + CLI export/history) está en el árbol de trabajo sin
commit. Revisar y, si el usuario lo autoriza, commitear en la rama actual; no hacer push
sin confirmación explícita. S-020 sigue bloqueada por herramientas no instaladas; no
declarar cobertura ni auditoría.

## Convenciones

- Español en documentacion y respuestas.
- Comandos en PowerShell, rutas con `/` en los documentos.
- Un commit por etapa TDD: test, fix, refactor.
- Antes de commit: fmt, clippy, tests, cobertura y revision de seguridad.