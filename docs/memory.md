# Memoria del proyecto — lupa

Este archivo existe para que una futura sesion pueda retomar sin repetir el contexto.

## Que es

Herramienta local en Rust para entender repos desconocidos (Radar) y revisar cambios (Lupa).
IA vía FreeLLMAPI en loopback (`127.0.0.1:31415`), modo estricto con citas, sin frontend, sin auto-fix.

## Estado al 2026-12-08

- Hitos 1 y 2 publicados en `374925e70451474fb5e0ce0cafd2dad69714b83a`; `origin/main` sigue en ese commit.
- Migración de Ollama a FreeLLMAPI en `e2c4fbf`. Hito 3 en `f9cec51` (`commits`, `compare`, `diff`); hito 4 en `15d1891` (`checks`); hito 5 en `f73255d` (`review_diff`) y su subcomando en `4c219b8`; hito 6 en `1f53478` (`ledger` y `export`). Todo local, sin push.
- La CLI expone `commits`, `compare`, `diff`, `checks` y `review`; `radar` y `doctor` siguen pendientes y la TUI con ratatui no está implementada.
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
5. Backend puro; sin diseno frontend (ADR 0005).
6. Git via CLI, refs validados, sin shell.
7. TDD con evidencia RED/GREEN en `docs/tdd-evidence.md`.

## Proximo paso exacto

El cierre de S-019 quedó en `f260f87`. El fix del parser de diff (S-022) está en el árbol
de trabajo con evidencia RED/GREEN y debe commitearse. Después, pedir autorización
explícita antes de cualquier push. S-020 sigue bloqueada por herramientas no instaladas;
no declarar cobertura ni auditoría. No hacer push sin confirmación del usuario.

## Convenciones

- Español en documentacion y respuestas.
- Comandos en PowerShell, rutas con `/` en los documentos.
- Un commit por etapa TDD: test, fix, refactor.
- Antes de commit: fmt, clippy, tests, cobertura y revision de seguridad.