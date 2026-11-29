# Backlog — lupa

Estado: S-001 a S-006 y el hardening de caché del hito 1 en `GREEN`; el resto en `Todo`. «Verde» significa tests, fmt y clippy en verde; el cierre formal del hito sigue pendiente por D-39/D-40 (cobertura y `audit` sin herramientas instaladas). Prioridad: Alta = hito 1, Media = hito 2-3, Baja = resto.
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

S-001 y S-003 comparten test: ambas se validan en la misma ficha. Está declarado.

Hardening adicional del hito 1: `cache_hardening_contract` cubre traversal del fingerprint, recálculo de huella, identidad del repo, GitFacts completos, redacción en la frontera, mensajes sin eco y errores de I/O irreparables. RED `c6f00cd`, GREEN `fd8748b`. La re-revisión añadió 3 regresiones (toda la evidencia saneada, `from_cache = false` al reconstruir, índice con GitFacts autoritativos): RED `0b1bbc9`, GREEN `8067e40`. `io_errors_contract` cubre la propagación de errores de I/O y el no eco de rutas: RED `69308d7`, GREEN `6c9bb16`; el refactor de identidad quedó en `e8d5baf`.

## EPIC-2 — Explicación con IA local y estricta

| ID | Historia | Prioridad | Hito | Test principal | Estado |
|---|---|---|---|---|---|
| S-007 | Construir dossier compacto con presupuesto y redacción | Media | 2 | `dossier_respects_budget_and_redacts_secrets` | Todo |
| S-008 | Cliente Ollama local sin secretos | Media | 2 | `ollama_client_rejects_remote_endpoint_and_missing_server` | Todo |
| S-009 | StrictValidator: afirmación sin cita pasa a «no lo sé» | Media | 2 | `strict_validator_converts_unsupported_claim_to_unknown` | Todo |
| S-010 | Caché de explicación por dossier + modelo + prompt | Media | 2 | `explanation_cache_key_includes_dossier_model_and_prompt` | Todo |
| S-011 | Consentimiento explícito antes de enviar el dossier | Media | 2 | `consent_required_before_dossier_is_sent` | Todo |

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