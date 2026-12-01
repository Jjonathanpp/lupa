# Backlog — lupa

Estado: S-001 a S-006, S-007, S-009, S-021 y el hardening de caché del hito 1 en `GREEN`; el resto en `Todo`. Hito 1 publicado en `a1df0b7`; hito 2 con 10 commits locales (`d40c26f` a `41afaa7`) pendientes de push. «Verde» significa tests, fmt y clippy en verde. El cierre del hito 1 quedó documentado con el primer par `a5d3baa`/`ebb9e75` y los 15 commits finales `ef00fb7`, `89d4369`, `3447dfb`, `3d77e13`, `3a059cb`, `96534c8`, `dee4fa2`, `fbae692`, `7825cce`, `3496ec2`, `9e65a46`, `e30ae7f`, `4d9e607`, `54f29b7`, `1bf1ae8`; el cierre documental `a1df0b7` se publicó en `origin/main` y `HEAD`, `main` y el remoto coinciden en `a1df0b7a9735290bcdf463cb313bf847eb55339a`. El cierre formal sigue pendiente por D-39/D-40 (cobertura y `audit` sin herramientas instaladas) y sin PR (`gh` no instalado). Prioridad: Alta = hito 1, Media = hito 2-3, Baja = resto.
Todas las incógnitas están cerradas en `docs/decisiones.md`.
El mapa oficial historia → test → evidencia está en `docs/tdd-evidence.md`.

## EPIC-1 — Radar: entender un repo desconocido

| ID | Historia | Prioridad | Hito | Test principal | Estado |
|---|---|---|---|---|---|
| S-001 | Extraer manifiestos, licencia y punto de entrada con cita | Alta | 1 | `radar_card_detects_rust_manifest_license_entrypoint_and_start_commands` | GREEN |
| S-002 | Extraer hechos de git: rama, HEAD, commits, dirty | Alta | 1 | `radar_card_includes_git_facts` | GREEN |
| S-003 | Inferir comandos de arranque desde README y manifiestos | Alta | 1 | `radar_card_detects_rust_manifest_license_entrypoint_and_start_commands` | GREEN |
| S-004 | Detectar tests, CI y riesgos simples (TODO, grandes, lockfile) | Alta | 1 | `radar_card_detects_tests_ci_and_simple_risks` | GREEN |
| S-005 | Calcular huella del repo y cachear la ficha | Alta | 1 | `second_visit_uses_cache_without_reextracting` | GREEN |
| S-006 | Panel Radar con menú [1][2][3] | Alta | 1 | `startup_panel_shows_radar_and_unavailable_menu_message` | GREEN |
| S-021 | Servir la ficha Radar en navegador local | Alta | 1 | `get_root_serves_radar_html_with_citations` | GREEN |

S-001 y S-003 comparten test: ambas se validan en la misma ficha. Está declarado.

S-021: la suite completa terminó en 26 passed, 0 failed con `cargo test --all-targets` tras `1bf1ae8`. Primer RED `a5d3baa` (`error[E0432]: unresolved import lupa::web`) y primer GREEN `ebb9e75` (20 passed en `web_contract`). Cierre final: RED `ef00fb7` (3 fallos: Host, cabeceras y drenaje), GREEN `89d4369`; RED `3447dfb` (misma huella al cambiar `README.md`), GREEN `3d77e13`; RED `3a059cb` (línea con solo LF devolvió `Ok`), GREEN/refactor `96534c8`; RED `dee4fa2` (Host `127.0.0.1:<puerto>` se comparaba contra `0` y daba 403), GREEN `fbae692` (puerto enlazado real); RED `7825cce` (`slow_partial_request_does_not_block_next_get` bloqueó 3,15 s), GREEN `3496ec2` (plazo total de 500 ms y por lectura de 100 ms); RED `9e65a46` (`host_ignores_lines_after_header_end` y `parse_request_rejects_lf_in_request_line`), GREEN `e30ae7f` (Host solo antes de `\r\n\r\n` y LF en request line → 400); RED `4d9e607` (argumento no UTF-8 podía provocar panic), GREEN `54f29b7` (`parse_args_from` devuelve `argumento no válido`); refactor `1bf1ae8` (fallos de I/O del servidor se propagan). `cargo fmt --all -- --check` y `cargo clippy --all-targets -- -D warnings` → exit 0. Cobertura, `audit` y PR siguen sin ejecutarse.

Hardening adicional del hito 1: `cache_hardening_contract` cubre traversal del fingerprint, recálculo de huella, identidad del repo, GitFacts completos, redacción en la frontera, mensajes sin eco y errores de I/O irreparables. RED `c6f00cd`, GREEN `fd8748b`. La re-revisión añadió 3 regresiones (toda la evidencia saneada, `from_cache = false` al reconstruir, índice con GitFacts autoritativos): RED `0b1bbc9`, GREEN `8067e40`. `io_errors_contract` cubre la propagación de errores de I/O y el no eco de rutas: RED `69308d7`, GREEN `6c9bb16`; el refactor de identidad quedó en `e8d5baf`.

## EPIC-2 — Explicación con IA local y estricta

| ID | Historia | Prioridad | Hito | Test principal | Estado |
|---|---|---|---|---|---|
| S-007 | Construir dossier compacto con presupuesto y redacción | Media | 2 | `dossier_respects_budget_and_redacts_secrets` | GREEN |
| S-008 | Cliente Ollama local sin secretos | Media | 2 | `ollama_client_rejects_remote_endpoint_and_missing_server` | GREEN |
| S-009 | StrictValidator: afirmación sin cita pasa a «no lo sé» | Media | 2 | `strict_validator_converts_unsupported_claim_to_unknown` | GREEN |
| S-010 | Caché de explicación por dossier + modelo + prompt | Media | 2 | `explanation_cache_key_includes_dossier_model_and_prompt` | Todo |
| S-011 | Consentimiento explícito antes de enviar el dossier | Media | 2 | `consent_required_before_dossier_is_sent` | Todo |

S-007: RED `ceadc47` con los 4 tests de `dossier_contract` fallando por presupuesto, secretos, inyección en cita, corte UTF-8 y cita insegura; GREEN `e4ee5f4`. Las revisiones Rust y seguridad cerraron el HIGH de citas sin redactar y el MEDIUM de traversal; verificación final con exit 0 en tests, fmt, clippy y diff.

S-008: RED inicial `7faf3df` por módulo `lupa::ollama` ausente, refijado por assertion con un stub. El hardening añadió RED de límite de respuesta y parser HTTP; el seguimiento de seguridad añadió `read_with_deadline_stops_a_slow_local_response`, cuyo RED quedó en `9341af3`. La re-revisión encontró que el reloj nacía tarde: RED `6c664ca` con `remaining_budget_shrinks_across_phases`. GREEN final `41afaa7`: endpoint fijo `http://127.0.0.1:11434`, modelo `llama3.2`, dossier como valor JSON, límite de 1.000.000 bytes, parser HTTP estricto y un único plazo de 30 s compartido por conectar, escribir y leer. `cargo test --all-targets`, `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` y `git diff --check` → exit 0.

S-009: RED `5638ebc` por módulo `lupa::strict` ausente, refijado por assertion con un stub. La re-revisión de seguridad encontró un HIGH (texto inventado con cita válida ajena) y la Rust pidió soportar citas de directorio sin línea (D-17); ambos RED se vieron fallar y se cerraron en el GREEN `9ac0aac` con 4 tests. Verificación completa con exit 0 en tests, fmt, clippy y diff.

## EPIC-3 — Lupa: commits, diferencias y revisión

| ID | Historia | Prioridad | Hito | Test principal | Estado |
|---|---|---|---|---|---|
| S-012 | Listar commits con campos obligatorios | Media | 3 | `list_commits_returns_required_fields_in_order` | Todo |
| S-013 | Comparar refs y mostrar archivos cambiados | Media | 3 | `compare_refs_rejects_invalid_ref_and_lists_changed_files` | Todo |
| S-014 | Ver diff con contexto y salto a archivo:línea | Media | 3 | `diff_view_uses_stable_context_and_line_links` | Todo |
| S-015 | Chequeos deterministas sobre el diff | Baja | 4 | `deterministic_checks_flag_secret_todo_large_file_and_missing_lockfile` | Todo |
| S-016 | Review de diff con IA y findings validados | Baja | 5 | `review_diff_validates_findings_and_degrades_without_ollama` | Todo |

## EPIC-4 — Entrega y memoria

| ID | Historia | Prioridad | Hito | Test principal | Estado |
|---|---|---|---|---|---|
| S-017 | Historial local append-only de sesiones | Baja | 6 | `ledger_append_survives_partial_write` | Todo |
| S-018 | Exportar resumen de PR en Markdown | Baja | 6 | `export_pr_summary_markdown_has_fixed_sections` | Todo |
| S-019 | README con demo y evidencia TDD publicada | Baja | 6 | `readme_demo_documents_tdd_evidence` | Todo |
| S-020 | Hardening de seguridad y cobertura >= 80% | Baja | 6 | `coverage_and_security_gates_pass` | Todo |

## Regla de priorización

No se empieza una historia del hito N+1 hasta que el hito N tenga RED/GREEN/refactor
documentado y los comandos de verificación en verde.