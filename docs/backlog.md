# Backlog — lupa

Estado: S-001 a S-011, S-021 y el hardening de caché del hito 1 en `GREEN`; S-012 a S-020 en `Todo`. Hito 1 publicado en `a1df0b7a9735290bcdf463cb313bf847eb55339a`; hito 2 con 24 commits de código (`d40c26f` a `443da6a`) y un commit documental posterior local, pendientes de push. «Verde» significa tests, fmt y clippy en verde en la verificación que se registró; no significa hito cerrado. El cierre del hito 1 quedó documentado con el primer par `a5d3baa`/`ebb9e75` y los 15 commits finales `ef00fb7`, `89d4369`, `3447dfb`, `3d77e13`, `3a059cb`, `96534c8`, `dee4fa2`, `fbae692`, `7825cce`, `3496ec2`, `9e65a46`, `e30ae7f`, `4d9e607`, `54f29b7`, `1bf1ae8`; el cierre documental `a1df0b7` se publicó en `origin/main`. El cierre de código quedó en `443da6a15be585620d23eff5e1028a325f8cfec0` y `origin/main` sigue en `a1df0b7a9735290bcdf463cb313bf847eb55339a`; el commit documental se añade después. La verificación final en `443da6a` quedó registrada: 145 passed / 0 failed, fmt, clippy y diff en verde. El cierre formal sigue pendiente por D-39/D-40 (cobertura y `audit` sin herramientas instaladas), sin PR (`gh` no instalado) con las revisiones finales de `ce79efc` hechas: Rust con ADVERTENCIA sin CRITICAL/HIGH y seguridad con riesgo BAJO sin hallazgos abiertos; la ventana TOCTOU local queda como deuda aceptada. Prioridad: Alta = hito 1, Media = hito 2-3, Baja = resto.
Todas las incógnitas están cerradas en `docs/decisiones.md`.
El mapa oficial historia → test → evidencia está en `docs/tdd-evidence.md`.

Límites del estado actual: el hito 2 está implementado en la librería, no expuesto en CLI ni en la web. `src/main.rs` sigue en las rutas del hito 1 (`--repo` y `--serve`, con sus opciones de puerto y directorio de datos) y no llama a `explain` ni a `explain_cached`; `--serve` sigue sirviendo solo el Radar. Push del hito 2: no autorizado. Cobertura numérica, `cargo audit`, PR con `gh` y prueba real con `ollama`: NO EJECUTADOS. La verificación final en `443da6a` sí se ejecutó y se registra abajo; las revisiones finales de `ce79efc` están hechas: Rust con ADVERTENCIA sin CRITICAL/HIGH y seguridad con riesgo BAJO sin hallazgos abiertos. La ventana TOCTOU local queda como deuda aceptada.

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
| S-010 | Caché de explicación por dossier + modelo + prompt | Media | 2 | `explain_cached_returns_cached_text_without_sending_dossier` | GREEN |
| S-011 | Consentimiento explícito antes de enviar el dossier | Media | 2 | `consent_required_before_dossier_is_sent` | GREEN |

S-007: RED `ceadc47` con los 4 tests de `dossier_contract` fallando por presupuesto, secretos, inyección en cita, corte UTF-8 y cita insegura; GREEN `e4ee5f4`. Las revisiones Rust y seguridad cerraron el HIGH de citas sin redactar y el MEDIUM de traversal; verificación final con exit 0 en tests, fmt, clippy y diff.

S-008: RED inicial `7faf3df` por módulo `lupa::ollama` ausente, refijado por assertion con un stub. El hardening añadió RED de límite de respuesta y parser HTTP; el seguimiento de seguridad añadió `read_with_deadline_stops_a_slow_local_response`, cuyo RED quedó en `9341af3`. La re-revisión encontró que el reloj nacía tarde: RED `6c664ca` con `remaining_budget_shrinks_across_phases`. GREEN final `41afaa7`: endpoint fijo `http://127.0.0.1:11434`, modelo `llama3.2`, dossier como valor JSON, límite de 1.000.000 bytes, parser HTTP estricto y un único plazo de 30 s compartido por conectar, escribir y leer. `cargo test --all-targets`, `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` y `git diff --check` → exit 0.

S-009: RED `5638ebc` por módulo `lupa::strict` ausente, refijado por assertion con un stub. La re-revisión de seguridad encontró un HIGH (texto inventado con cita válida ajena) y la Rust pidió soportar citas de directorio sin línea (D-17); ambos RED se vieron fallar y se cerraron en el GREEN `9ac0aac` con 4 tests. Verificación completa con exit 0 en tests, fmt, clippy y diff.

S-010: RED de la clave `2b907e7` (la clave no separaba bien huella, dossier, modelo y versión del prompt) y GREEN `d981832`: la clave pasó a ser sha256 del prefijo `lupa-explanation-v1` más huella, dossier, modelo y `prompt_version`, con longitudes big-endian por campo y salida hex minúsculo de 64. Las revisiones previas de esta fase (solo clave) no encontraron hallazgos de seguridad; la revisión Rust advirtió que la clave estaba inerta. Por eso se cableó: RED `111a0a7` (`explain_cached` no consultaba la caché) y GREEN `49c9073`: `ensure_consent` compartido exige permiso antes de leer, la nueva variante `CacheUnavailable` imprime `caché no disponible\n`, en acierto no se llama al transporte y un fallo de caché nunca se convierte en envío. La caché guarda en `<data_dir>/cache/explanation/<clave>.txt` y valida clave hex, symlinks, tamaño (1.000.000 bytes) y UTF-8 con errores fijos. `explanation_cache_contract` → 10/10 y `cargo fmt --all -- --check` → exit 0 tras `49c9073`.

Tras la revisión Rust y de seguridad de `49c9073` aparecieron dos hallazgos HIGH/MEDIO: el límite de 1.000.000 bytes se comprobaba después de `fs::read`, y un junction en `<data_dir>/cache` podía sacar lectura y escritura de `<data_dir>`. RED `fa41b6b`: fallaron los contratos Windows `explanation_cache_load_rejects_junction_parent` y `explanation_cache_save_rejects_junction_parent`; además `oversized_cached_file_is_rejected_before_reading` dio RED por compilación porque faltaba `read_explanation_file`. GREEN `ce79efc`: `ensure_plain_directory` y `ensure_cache_directories` validan `cache` y `cache/explanation` antes y después de `create_dir_all`; `read_explanation_file` mide con `fs::metadata` antes de `fs::read` y vuelve a comprobar el tamaño leído. El límite sigue siendo 1.000.000 bytes y el error fijo es `caché corrupta: explicación inválida`. El test unitario usa un directorio temporal único por timestamp; el guard del junction se destruye antes que los `TempRepo` y borra solo el junction con `remove_dir`, nunca el destino. `443da6a` añadió `explanation_cache_rejects_junction_at_second_level`: junction en `data/cache/explanation` para `load` y `save`, sin sobrescribir el destino; `explanation_cache_contract` → 13/13. Verificación final en `443da6a`: `cargo test --all-targets` → exit 0, 145 passed / 0 failed en 22 bloques; fmt, clippy y diff → exit 0; el escaneo de secretos solo encontró la cadena sintética `sk-live-SECRETVALUE` en `src/redaction.rs`. Revisión Rust final de `ce79efc`: ADVERTENCIA, sin CRITICAL/HIGH; los 2 HIGH previos quedaron cerrados; quedaban MEDIUM/LOW de TOCTOU residual por validar rutas en vez de handles y la prueba de junction en segundo nivel, cerrada esta última en `443da6a`. Revisión de seguridad final: riesgo BAJO, 0 críticos, 0 altos, 0 medios abiertos y 0 bajos nuevos; los 2 hallazgos previos cerrados; sin regresiones de consentimiento, envío tras fallo de caché, filtrado de errores ni llamadas remotas nuevas. Queda 1 observación BAJA aceptada: ventana TOCTOU local, ya aceptada también para la caché del Radar.

S-011: RED `e03b501` con `consent_required_before_dossier_is_sent` fallando por `sin consentimiento no se envía left: 1 right: 0`. La fixture se ajustó en `271a987` y el RED pasó a fallar por `called Result::unwrap_err() on an Ok value: "explicación"`. GREEN `43b6e5b`: la puerta `consent.ok_or(ExplanationError::ConsentRequired)?` queda antes de `generate`. Las re-revisiones Rust y seguridad encontraron un HIGH: `ollama::generate` seguía público y `Consent` era forjable. RED `48c2e2d` con 4 fallos por assertion; GREEN `1815fd1` cerró el bypass con campo privado y hash del dossier en `Consent`, `generate`/`tcp_transport` como `pub(crate)`, `explain_at` como puerta única y `explain_local` usando el transporte real. `d47bd80` añadió 2 contratos directos de consentimiento (`local_path_requires_consent_before_connecting` y `explain_local_rejects_consent_bound_to_other_dossier`) y subió de 1 s a 2 s el plazo en dos tests web; como el bloqueo original era de 3,15 s, la señal RED se conserva. `cargo test --test consent_contract` → 9 passed, 0 failed y `cargo test --test ollama_contract` → 2 passed en la verificación tras `d47bd80`; antes de ese commit se registró `cargo test --all-targets` → 127 passed, 0 failed y después no se anotó un total exacto nuevo (la corrida completa reportó todos los bloques en verde). fmt, clippy y diff → exit 0 en la verificación hecha tras `d47bd80`.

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