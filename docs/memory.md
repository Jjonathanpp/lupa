# Memoria del proyecto — lupa

Este archivo existe para que una futura sesion pueda retomar sin repetir el contexto.

## Que es

Herramienta local en Rust para entender repos desconocidos (Radar) y revisar cambios (Lupa).
IA vía FreeLLMAPI en loopback (`127.0.0.1:31415`), modo estricto con citas, sin frontend, sin auto-fix.

## Estado al 2026-12-06

- Hito 1 y hito 2 publicados. `HEAD`, `main` y `origin/main` coinciden en `374925e70451474fb5e0ce0cafd2dad69714b83a`.
- Migración de Ollama a FreeLLMAPI aplicada en el árbol de trabajo, aún sin commit ni push: `src/llm.rs` sustituye a `src/ollama.rs`, `tests/llm_contract.rs` sustituye a `tests/ollama_contract.rs`.
- `cargo test --all-targets` → exit 0, 182 passed / 0 failed en 26 bloques; `cargo fmt --all -- --check` y `cargo clippy --all-targets -- -D warnings` → exit 0.
- Prueba real con FreeLLMAPI abierto: `lupa --repo . --explain --yes` → exit 0 en 11,1 s; respuesta cacheada y reducida a `no lo sé` porque el modelo gratuito no citó.
- Herramientas pendientes: `cargo llvm-cov`, `cargo audit` y `gh` no instalados. Cobertura, auditoría y PR siguen NO EJECUTADOS.
- Documentación actualizada a FreeLLMAPI: README, decisiones, config, backlog, evidencia, threat model, ADR 0009 (supera ADR 0002).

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

La migración a FreeLLMAPI está verificada en el árbol de trabajo (`cargo test --all-targets`
182 passed / 0 failed, fmt y clippy en exit 0). Queda hacer commit con la autoría del
proyecto y pedir autorización explícita antes de cualquier push. No hacer push sin
confirmación del usuario.

## Convenciones

- Español en documentacion y respuestas.
- Comandos en PowerShell, rutas con `/` en los documentos.
- Un commit por etapa TDD: test, fix, refactor.
- Antes de commit: fmt, clippy, tests, cobertura y revision de seguridad.