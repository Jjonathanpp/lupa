# Evidencia TDD — lupa

Registro real de RED y GREEN. Si un comando no se ejecutó, se escribe `No ejecutado` o `NO MEDIDA`; nunca se inventa un resultado.
Los nombres de test por historia están en `docs/backlog.md`.

## Comandos base

- Test completo: `cargo test --all-targets`.
- Formato: `cargo fmt --all`.
- Lint: `cargo clippy --all-targets -- -D warnings`.
- Cobertura: `cargo llvm-cov --all-features --workspace --fail-under-lines 80` → NO EJECUTADO. Salida real: `error: no such command: llvm-cov` (herramienta no instalada). La puerta del 80% queda pendiente, no se comparte como superada.
- Auditoría de dependencias: `cargo audit --version` → NO EJECUTADO. Salida real: `error: no such command: audit`.

## Registro — Hito 1

| Historia | Test | RED | GREEN | Refactor | Estado |
|---|---|---|---|---|---|
| S-001/S-003 | `radar_card_detects_rust_manifest_license_entrypoint_and_start_commands` | `cargo test --test radar_deterministic -- --nocapture` salió exit 1: módulos `lupa::domain`, `lupa::git` y `lupa::radar` inexistentes. | El mismo comando salió exit 0: `3 passed; 0 failed`. | `cargo fmt --all` y `cargo clippy --all-targets -- -D warnings` con exit 0. | GREEN |
| S-002 | `radar_card_includes_git_facts` | Mismo RED del ciclo #1 (módulos inexistentes). | Incluido en las 3 pruebas en verde del ciclo #1. | Sin cambios específicos. | GREEN |
| S-004 | `radar_card_detects_tests_ci_and_simple_risks` | Mismo RED del ciclo #1 (módulos inexistentes). | Incluido en las 3 pruebas en verde del ciclo #1. | Sin cambios específicos. | GREEN |
| Hardening A-1/M-1/M-2/M-3/B-1 | 8 targets de regresión | `facts_contract`, `evidence_contract`, `fingerprint_contract`, `repo_id_contract`, `git_subdir_contract`, `git_status_contract`, `redaction_contract` y `--lib is_valid_claim...` salieron exit 1 por los defectos buscados: orden `["a.txt", "B.txt"]`, cita inexistente `.github/workflows/ci.yml:1`, `missing.txt` considerado seguro, ruta `sub/..` sin canonizar, `npm start` sin script, secreto `sk-test-123` en la ficha y funciones `is_valid_claim`/`resolve_binary` ausentes. | `cargo test --all-targets` salió exit 0: 20 passed, 0 failed. | `cargo fmt --all` aplicado; `cargo clippy --all-targets -- -D warnings` salió exit 0. | GREEN |
| Seguridad A-1 (seguimiento) | `git_binary_is_resolved_to_absolute_path`, `secret_in_git_subject_and_branch_is_redacted_in_card_json`, `empty_manifest_does_not_keep_an_invalid_line_reference`, `redacts_compound_keys_bearer_and_quoted_values` | `cargo test --no-fail-fast --test git_binary_contract --test redaction_contract --test facts_contract` salió exit 1: `binario no absoluto: git`; subject `fix: password=sk-test-123` y branch `feature/api-key=sk-test-999` en el JSON; `ManifestInfo { path: "Cargo.toml", line: 1 }` con archivo vacío; `password: [REDACTED] abc123`. | Tras separar el GREEN previo en `be19cb1` y fijar RED en `31c7c6e`, `cargo test --all-targets` salió exit 0: 26 passed, 0 failed. | `cargo fmt --all` y `cargo clippy --all-targets -- -D warnings` con exit 0; commit `132a282`. | GREEN |
| Refactor UNC | `normalize_text_handles_unc_and_trailing_slash` | `cargo test --lib radar::tests::normalize_text_handles_unc_and_trailing_slash` salió exit 1 con `not yet implemented`. | `cargo test --all-targets` salió exit 0: 27 passed, 0 failed. | `cargo fmt --all` y `cargo clippy --all-targets -- -D warnings` con exit 0; commit `d1ed2b5`. | GREEN |
| Seguridad A-1 (Bearer aislado) | `redacts_isolated_bearer_value`, `isolated_bearer_in_git_facts_is_redacted_in_card_json` | `cargo test --lib redaction::tests::redacts_isolated_bearer_value` salió exit 1: `Authorization: sk-live-SECRETVALUE[REDACTED]`; el contrato JSON mostró `feature/sk-branch-777[REDACTED]` y `fix: sk-subject-888[REDACTED]`. | `cargo test --all-targets` salió exit 0: 29 passed, 0 failed. | `cargo fmt --all` y `cargo clippy --all-targets -- -D warnings` con exit 0; commit `0684c79`. | GREEN |
| Re-revisión Bearer (comillas y sobre-redacción) | `redacts_quoted_bearer_value_without_leaking_fragment`, `leaves_normal_language_mentions_of_keywords_untouched` | `cargo test --lib redaction::tests` salió exit 1: `[REDACTED] def"` y `fix token [REDACTED] race`. | `cargo test --all-targets` salió exit 0: 31 passed, 0 failed. | `cargo fmt --all` y `cargo clippy --all-targets -- -D warnings` con exit 0; commit `ed84d38`. | GREEN |
| Seguridad (refs) | `invalid_ref_errors_do_not_echo_the_reference` | `cargo test --test git_ref_contract` salió exit 1: `repo inválido: ref invalida: feature/token=abc`. | `cargo test --all-targets` salió exit 0: 32 passed, 0 failed. | `cargo fmt --all` y `cargo clippy --all-targets -- -D warnings` con exit 0; commit `5f885f3`. | GREEN |
| Seguridad (status bytes) | `status_with_non_utf8_bytes_marks_repo_dirty` | `cargo test --test git_status_contract status_with_non_utf8_bytes_marks_repo_dirty` salió exit 1: `Utf8(FromUtf8Error { bytes: [255], ... })`. | `cargo test --all-targets` salió exit 0: 33 passed, 0 failed. | `cargo fmt --all` y `cargo clippy --all-targets -- -D warnings` con exit 0; commit `5763a0c`. | GREEN |
| Radar (licencia JSON y lockfile) | `package_json_license_is_detected_with_its_line`, `non_utf8_lockfile_is_still_reported_as_manifest_info` | `cargo test --test facts_contract` salió exit 1: `debe detectar la licencia del manifest` y `manifiestos: [ManifestInfo { path: "Cargo.toml", kind: "manifest", line: 2 }]`. | `cargo test --all-targets` salió exit 0: 35 passed, 0 failed. | `cargo fmt --all` y `cargo clippy --all-targets -- -D warnings` con exit 0; commit `d78fa45`. | GREEN |
| Hardening LOW (git.com y repo_id) | `git_binary_is_resolved_from_com_extension_in_path`, `normalize_rejects_paths_that_cannot_be_canonicalized` (renombrado a `repo_id_rejects_paths_that_cannot_be_canonicalized` en `e8d5baf`) | `cargo test --all-targets` salió exit 1: `no method named is_err found for struct String`; `cargo test --test git_binary_contract git_binary_is_resolved_from_com_extension_in_path` salió exit 1: `debe encontrar git.com en PATH: InvalidConfig("no se encontro git en PATH")`. | `cargo test --all-targets` salió exit 0 con los dos tests en verde. | `cargo fmt --all` y `cargo clippy --all-targets -- -D warnings` exit 0; commit `d09fa65`. | GREEN |
| S-005 | `second_visit_uses_cache_without_reextracting` | `cargo test --test cache_contract` salió exit 1 con `error[E0433]: cannot find cache in lupa` (módulo inexistente). | `cargo test --all-targets` salió exit 0: 41 passed, 0 failed. | `cargo fmt --all --check` y `cargo clippy --all-targets -- -D warnings` exit 0; commit `4177b8d`. | GREEN |
| S-006 | `startup_panel_shows_radar_and_unavailable_menu_message` | `cargo test --test panel_contract -- --nocapture` salió exit 1 con `error[E0432]: unresolved import lupa::panel` (módulo ausente). | `cargo test --all-targets` salió exit 0: 48 passed, 0 failed; los 5 tests de `panel_contract` en verde. | `cargo fmt --all --check` y `cargo clippy --all-targets -- -D warnings` exit 0; commit `76c2f90`. | GREEN |
| Hardening de caché (traversal, invalidación, identidad, redacción e I/O) | 8 tests de `cache_hardening_contract` más 1 test unitario de `safe_card_path` | `cargo test --test cache_hardening_contract -- --nocapture` salió exit 1 con 8 failures por assertion: firmas `../../escape` y absolutas aceptadas, ficha de otro repo servida, cambio de contenido ignorado, secretos `sk-claim-111`/`sk-risk-222`/`sk-branch-333`/`sk-note-444` publicados, eco de `sk-index-777` en el error y extracción pese a índice no reparable. El primer intento de RED se descartó por un error de compilación en un test de Windows; se sustituyó por un caso multiplataforma antes de fijar el checkpoint. | `cargo test --test cache_hardening_contract -- --nocapture` salió exit 0: 8 passed, 0 failed. `cargo test --all-targets` salió exit 0: 57 passed, 0 failed. | `cargo fmt --all`, `cargo clippy --all-targets -- -D warnings` y `cargo test --all-targets` con exit 0; commit `fd8748b`. | GREEN |
| Regresiones de la revisión de caché (evidencia, `from_cache`, índice) | 11 tests de `cache_hardening_contract` | `cargo test --test cache_hardening_contract -- --nocapture` salió exit 1: 3 failures por assertion: `../../secret.txt` en la ficha, `from_cache` falsificado por el builder y `head_full` del builder en el índice. | El mismo comando salió exit 0: 11 passed, 0 failed; `cargo test --all-targets` en verde. | `cargo fmt --all` y `cargo clippy --all-targets -- -D warnings` con exit 0; commits `0b1bbc9`/`8067e40`. | GREEN |
| Propagación de errores de I/O y eco de rutas | 4 tests de `io_errors_contract` | `cargo test --test io_errors_contract -- --nocapture` salió exit 1 con 4 failures por assertion: extracción y huella sobre raíz ilegible devolvían resultados, un `Cargo.toml` directorio se omitía y el error ecoaba `../sk-test-secret.txt`. | El mismo comando salió exit 0: 4 passed, 0 failed. `cargo test --all-targets` salió exit 0: 64 passed, 0 failed. | `cargo fmt --all`, `cargo fmt --all --check` y `cargo clippy --all-targets -- -D warnings` con exit 0; commits `69308d7`/`6c9bb16`. | GREEN |
| Identidad del repo (refactor) | `repo_id_rejects_paths_that_cannot_be_canonicalized`, `normalize_text_handles_unc_and_trailing_slash`, `repo_id_is_canonical_path_with_forward_slashes` | Sin RED nuevo: refactor sin cambio de comportamiento sobre tests ya verdes. | `cargo test --all-targets` salió exit 0: 64 passed, 0 failed. | `cargo fmt --all --check` y `cargo clippy --all-targets -- -D warnings` con exit 0; commit `e8d5baf`. | GREEN |
| S-021 — primera vista web | 20 tests de `tests/web_contract.rs` (principal: `get_root_serves_radar_html_with_citations`) | `cargo test --test web_contract -- --nocapture` salió exit 1 con `error[E0432]: unresolved import lupa::web`. | El mismo comando salió exit 0: 20 passed, 0 failed; `cargo test --all-targets` salió exit 0 (en ese punto no se registró el total exacto; el total final se registra en el checkpoint 47). | `cargo fmt --all -- --check` y `cargo clippy --all-targets -- -D warnings` con exit 0; commits `a5d3baa`/`ebb9e75`. | GREEN (inicial) |
| S-021 — hardening web | `unknown_host_returns_403_without_radar_html`, `html_response_has_defense_in_depth_headers`, `oversized_request_does_not_block_the_next_request` | `cargo test --test web_contract -- --nocapture` salió exit 1 con 3 failures por assertion (Host remoto aceptado, cabeceras ausentes y petición grande que bloquea). Commit `ef00fb7`. | El mismo comando salió exit 0 tras `89d4369`; Host local obligatorio, cabeceras fijas y drenaje con plazo corto. | `cargo fmt --all -- --check` y `cargo clippy --all-targets -- -D warnings` con exit 0. | GREEN |
| S-021 — caché web vieja | `changed_repo_is_reflected_on_next_get` | RED: la huella era la misma antes y después de cambiar `README.md`; el siguiente GET servía la ficha vieja. Commit `3447dfb`. | Tras `3d77e13`, cada GET pasa por `cache::load_or_build` y la huella cambia en el siguiente GET. | `cargo fmt --all -- --check` y `cargo clippy --all-targets -- -D warnings` con exit 0. | GREEN |
| S-021 — parser estricto | `parse_request_rejects_lf_only_request_line` | RED: `parse_request` devolvió `Ok` donde debía `Err(RequestError::Malformed)` con una línea que termina solo en LF. Commit `3a059cb`. | Tras `96534c8`, `cargo test --test web_contract -- --nocapture` salió exit 0: 24 passed, 0 failed; `cargo test --all-targets` salió exit 0. | `cargo fmt --all -- --check` y `cargo clippy --all-targets -- -D warnings` con exit 0. | GREEN |
| S-021 — Host con puerto efímero | `host_with_actual_ephemeral_port_is_allowed` | RED: con `--port 0`, el Host real `127.0.0.1:<puerto>` se comparaba contra el puerto configurado `0` y devolvía 403. Commit `dee4fa2`. | Tras `fbae692`, la comparación usa el puerto enlazado real de `listener.local_addr()`. | Verificado en la suite final tras `1bf1ae8`. | GREEN |
| S-021 — petición lenta | `slow_partial_request_does_not_block_next_get` | RED: bloqueó 3,15 s y falló el plazo de 1 s para el siguiente GET. Commit `7825cce`. | Tras `3496ec2`, la lectura total tiene plazo de 500 ms y cada lectura 100 ms. | Verificado en la suite final tras `1bf1ae8`. | GREEN |
| S-021 — cabeceras estrictas | `host_ignores_lines_after_header_end`, `parse_request_rejects_lf_in_request_line` | RED: ambos fallaron; el Host se leía después de `\r\n\r\n` y la request line con LF no se rechazaba. Commit `9e65a46`. | Tras `e30ae7f`, el Host se lee solo antes de `\r\n\r\n` y la request line con LF responde 400. | Verificado en la suite final tras `1bf1ae8`. | GREEN |
| S-021 — argumento no UTF-8 | `invalid_unicode_argument_returns_error` | RED: un argumento no UTF-8 podía provocar panic en el parseo con `env::args()`. Commit `4d9e607`. | Tras `54f29b7`, `parse_args_from` usa `env::args_os()` y devuelve `LupaError::InvalidConfig("argumento no válido")`. | Verificado en la suite final tras `1bf1ae8`. | GREEN |
| S-021 — fallos de I/O del servidor | Sin test nuevo | Sin RED nuevo: refactor sobre contratos ya verdes. | `1bf1ae8` propaga errores de `shutdown` y `drain` en la ruta del servidor. | `cargo fmt --all -- --check` y `cargo clippy --all-targets -- -D warnings` → exit 0; `cargo test --all-targets` → 26 passed, 0 failed. | GREEN |

## Registro — Hito 2

| Historia | Test | RED | GREEN | Refactor | Estado |
|---|---|---|---|---|---|
| S-007 | 4 tests de `tests/dossier_contract.rs` | `cargo test --test dossier_contract` salió exit 1: el dossier no respetaba el presupuesto de 12000 caracteres, publicaba `sk-test-123`, `hunter2` y `abc123`, partía un carácter UTF-8 y aceptaba `../../secreto.txt` y `README.md:0`. Checkpoint `ceadc47`. | El mismo comando salió exit 0: 4 passed, 0 failed; límite exacto de caracteres, redacción central, citas saneadas y corte entre caracteres. Checkpoint `e4ee5f4`. | Revisiones Rust y seguridad cerraron el HIGH de citas sin redactar y el MEDIUM de citas con traversal; `cargo test --all-targets`, `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` y `git diff --check` → exit 0. | GREEN |
| S-009 | 4 tests de `tests/strict_contract.rs` | Primer RED por compilación: `error[E0432]: unresolved import lupa::strict`. Refijado con un stub: falló `convierte afirmación sin cita` (`"Afirmación inventada"` vs `"no lo sé"`). La re-revisión de seguridad añadió `strict_validator_rejects_text_not_supported_by_cited_line` (falló con `"El sistema usa microservicios en Kubernetes"`) y la Rust `strict_validator_accepts_directory_citation_without_line` (falló con `no lo sé`). Checkpoint `5638ebc`. Estos dos RED no tienen checkpoint propio: se registran juntos en el GREEN `9ac0aac`. | `cargo test --test strict_contract` salió exit 0: 4 passed, 0 failed. `supported_by_cited_lines` exige palabra compartida con la línea citada; `supported_by_folder` cubre las citas de directorio sin línea de D-17. Checkpoint `9ac0aac`. | `cargo test --all-targets`, `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` y `git diff --check` → exit 0. Se corrigió el aviso de clippy `cloned_ref_to_slice_refs` antes del commit. | GREEN |

| S-008 | 3 tests de `tests/ollama_contract.rs` más 4 tests unitarios en `src/ollama.rs` | Primer RED por módulo ausente (`7faf3df`), refijado por assertion con un stub. El hardening añadió RED de límite de respuesta y parser HTTP; el seguimiento de seguridad añadió `read_with_deadline_stops_a_slow_local_response`, que falló con `un goteo lento debe agotar el plazo total`. Checkpoint `9341af3`. La re-revisión encontró que el reloj nacía tarde: `remaining_budget_shrinks_across_phases` falló con `las fases deben compartir el mismo reloj`. Checkpoint `6c664ca`. | `cargo test --lib ollama::tests` → 4 passed; `cargo test --test ollama_contract` → 3 passed; `cargo test --all-targets` → exit 0, con el bloque final de `web_contract` en 26 passed y 0 failed. Checkpoint `41afaa7`. | `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` y `git diff --check` → exit 0. Las re-revisiones Rust y seguridad cerraron rechazo remoto, prompt como dato, límite de tamaño, parser HTTP y plazo total compartido por conectar, escribir y leer. Queda como responsabilidad del llamador entregar un dossier ya redactado y limitado por `dossier::build`. | GREEN |

## Checkpoints Git verificados

1. `f82a09e test: reproducer for deterministic radar card` — RED del ciclo #1, en la rama activa `main`.
2. `5758259 feat: build deterministic radar card from repo facts` — GREEN funcional del ciclo #1.
3. `3463f64 test: reproducers for radar hardening` — RED de los 8 contratos de regresión.
4. `be19cb1 fix: harden radar citations redaction and git boundary` — GREEN del hardening revisado.
5. `31c7c6e test: reproducers for security hardening follow-up` — RED del seguimiento de seguridad.
6. `132a282 fix: resolve git binary safely and redact every published field` — GREEN del seguimiento.
7. `d1ed2b5 refactor: normalize windows UNC repo ids` — refactor final; suite en verde (27 tests).
8. `0cfa8a9 test: reproducers for isolated bearer secret leak` — RED del hallazgo HIGH de re-revisión.
9. `0684c79 fix: redact isolated bearer values with per-pattern replacement` — GREEN; suite en verde (29 tests).
10. `ad17fa4 test: reproducers for bearer quoting and keyword over-redaction` — RED de la re-revisión de Bearer.
11. `ed84d38 fix: avoid bearer fragments and keyword over-redaction` — GREEN; suite en verde (31 tests).
12. `51ece04 test: reproducer for invalid ref error leak` — RED del eco de refs.
13. `5f885f3 fix: stop echoing invalid git refs in errors` — GREEN; suite en verde (32 tests).
14. `03bca5c test: reproducer for non-utf8 git status` — RED de `status` con bytes no UTF-8.
15. `5763a0c fix: treat git status output as bytes` — GREEN; suite en verde (33 tests).
16. `6cc076b test: reproducers for json license and non-utf8 lockfile` — RED de licencia JSON y lockfile.
17. `d78fa45 fix: detect json licenses and keep non-utf8 lockfile evidence` — GREEN; suite en verde (35 tests).
18. `9750ec8 test: reproducers for com binary and unsafe repo id fallback` — RED de los dos hallazgos LOW.
19. `d09fa65 fix: resolve com binaries and reject uncanonical repo ids` — GREEN de esos hallazgos.
20. `69ca22f test: reproducers for radar cache and content fingerprint` — RED de S-005.
21. `4177b8d fix: cache radar cards by fingerprint with cheap invalidation` — GREEN de S-005; suite en verde (41 tests).
22. `1f71153 test: reproducer for hito 1 line panel` — RED de S-006; fallo `error[E0432]: unresolved import lupa::panel`.
23. `76c2f90 feat: add hito 1 line panel with unavailable menu messages` — GREEN de S-006; suite en verde (48 tests).
24. `c6f00cd test: reproducers for cache hardening boundary` — RED válido de los 8 contratos de caché; todos fallaron por assertion.
25. `fd8748b fix: harden radar cache boundary and central redaction` — GREEN del hardening; suite en verde (57 tests).
26. `0b1bbc9 test: reproduce cache review regressions` — RED de 3 contratos nuevos; 8 passed, 3 failed, todos por assertion.
27. `8067e40 fix: sanitize all card evidence and keep cache facts authoritative` — GREEN; 11 passed en el contrato de caché.
28. `69308d7 test: reproduce io propagation regressions` — RED de 4 contratos de I/O; 0 passed, 4 failed por assertion.
29. `6c9bb16 fix: propagate io errors instead of producing partial cards` — GREEN de la propagación.
30. `e8d5baf refactor: keep repo identity out of radar` — identidad en `src/repo.rs`; suite en verde (64 tests).
31. `a5d3baa test: reproducer for local radar web view` — RED de S-021; fallo de compilación `error[E0432]: unresolved import lupa::web`.
32. `ebb9e75 feat: serve local radar card over loopback http` — primer GREEN de S-021; 20 passed en `web_contract`, `cargo test --all-targets` en verde, fmt y clippy limpios.
33. `ef00fb7 test: reproducer for local web hardening` — RED de 3 tests: Host remoto, cabeceras de defensa y drenaje de petición grande.
34. `89d4369 fix: harden local web server` — GREEN del hardening: Host local obligatorio, cabeceras en toda respuesta y drenaje con plazo corto.
35. `3447dfb test: reproducer for stale web radar cache` — RED de caché vieja: misma huella antes y después de cambiar `README.md`.
36. `3d77e13 fix: revalidate radar cache on every web request` — GREEN: revalidación en cada GET sin ficha en memoria.
37. `3a059cb test: reproducer for strict http request line` — RED del parser: línea con solo LF devolvió `Ok`.
38. `96534c8 refactor: tighten local web request handling` — GREEN del cierre de hardening, caché y parser; 24 passed en `web_contract`, `cargo test --all-targets`, fmt y clippy en verde en ese punto.
39. `dee4fa2 test: reproducer for ephemeral port host check` — RED del Host con `--port 0`: el puerto real se comparaba contra `0` y daba 403.
40. `fbae692 fix: validate host against the bound web port` — GREEN: Host compara con el puerto enlazado real.
41. `7825cce test: reproducer for slow local web request` — RED de `slow_partial_request_does_not_block_next_get`: bloqueó 3,15 s.
42. `3496ec2 fix: bound total local web request read time` — GREEN: plazo total de 500 ms y plazo por lectura de 100 ms.
43. `9e65a46 test: reproducer for strict web headers` — RED de `host_ignores_lines_after_header_end` y `parse_request_rejects_lf_in_request_line`.
44. `e30ae7f fix: limit web parsing to request headers` — GREEN: Host solo antes de `\r\n\r\n` y LF en request line rechazado con 400.
45. `4d9e607 test: reproducer for non unicode cli argument` — RED del argumento no UTF-8 que podía causar panic.
46. `54f29b7 fix: reject non unicode cli arguments` — GREEN: `parse_args_from` devuelve `argumento no válido`.
47. `1bf1ae8 refactor: propagate local web io failures` — Refactor final: se propagan fallos de I/O del servidor; suite en verde (26 passed), fmt y clippy limpios.
48. `ceadc47 test: reproducer for dossier budget and redaction` — RED de S-007: 4 fallos por assertion sobre presupuesto, redacción, UTF-8 y citas.
49. `e4ee5f4 feat: build compact redacted dossier for local model` — GREEN de S-007: 4 passed en `dossier_contract`.
50. `5638ebc test: reproducer for strict validator` — RED de S-009: `unresolved import lupa::strict`, refijado por assertion con un stub.
51. `9ac0aac feat: add strict validator with evidence backed claims` — GREEN de S-009: 4 passed en `strict_contract`; incluye los dos RED de re-revisión.
52. `7faf3df test: reproducer for local ollama client` — RED inicial de S-008 por módulo `lupa::ollama` ausente, refijado por assertion con un stub.
53. `9341af3 test: reproducer for total Ollama timeout` — RED del seguimiento de seguridad: `read_with_deadline_stops_a_slow_local_response` falló con el stub.
54. `f52f4a6 fix: enforce total Ollama response timeout` — GREEN parcial de S-008: plazo total recalculado por lectura, límite de tamaño en la ruta real y suite completa en verde.
55. `6c664ca test: reproducer for shared Ollama phase budget` — RED del matiz de re-revisión: `remaining_budget` devolvía siempre el límite completo.
56. `41afaa7 fix: share one Ollama timeout across all phases` — GREEN final de S-008: un `Instant` antes de `connect_timeout` y `remaining_budget` para conectar, escribir y leer.

Los commits 48 a 56 son locales: `origin/main` sigue en `a1df0b7` y el push del hito 2 está pendiente de confirmación. Todos tienen como autor y committer a Jjonathanpp <174202514+Jjonathanpp@users.noreply.github.com>, sin coautores.

Los commits 31 a 47 tienen como autor y committer a Jjonathanpp <174202514+Jjonathanpp@users.noreply.github.com>, sin coautores. Se publicaron en `origin/main`; el cierre documental `a1df0b7` dejó `HEAD`, `main` y el remoto en el mismo SHA.

## Re-revisión de `fd8748b`

Tres revisiones independientes (general, seguridad y Rust) coincidieron en tres brechas: `redacted()` no saneaba todas las evidencias, `load_or_build` podía servir `from_cache: true` falsificado y el índice usaba los `GitFacts` del builder en vez de los leídos de git. Se cerraron con `0b1bbc9`/`8067e40`. La revisión de seguridad también pidió propagar errores de I/O en la extracción y la huella: se cerró con `69308d7`/`6c9bb16`, incluido un mensaje de error fijo que no repite la ruta. La duplicación de `normalize` entre `radar` y `cache` se cerró con `e8d5baf`.
Quedan como limitaciones aceptadas para uso local monoproceso: escrituras de caché sin lock ni rename atómico, y la ventana TOCTOU entre validar y leer una ruta. Ninguna de las revisiones encontró traversal explotable vía `fingerprint` ni fuga desde errores de serde o git.

## Re-revisión de seguridad sobre `8c65cbe`

El revisor confirmó que el HIGH previo de Bearer aislado estaba cerrado en `8c65cbe`.
También informó de dos hallazgos nuevos y uno documental, cerrados después:
fuga parcial con `Bearer "abc def"` y sobre-redacción de lenguaje natural (`ed84d38`);
eco de refs inválidas (`5f885f3`); `status` con bytes no UTF-8 (`5763a0c`);
licencia en `package.json` y lockfile no UTF-8 (`d78fa45`).
La frase que decía «antes de guardar la caché» era inexacta porque la caché no existe todavía;
se corrigió en `docs/config-example.md` y en esta evidencia.
Los dos hallazgos LOW que quedaban (`git.com` en `PATHEXT` y el fallback inseguro de `repo_id`) se cerraron con el RED de `9750ec8` y el GREEN de `d09fa65`.

## Garantías cubiertas por los tests en verde

- La ficha detecta Rust, licencia MIT, entrada `src/main.rs`, arranque, tests, CI y riesgos simples del repo demo.
- Los hechos Git salen de HEAD, con rama, subject y cantidad de commits alcanzables desde HEAD.
- Toda claim publicada tiene evidencia dentro del repo, archivo existente y línea existente.
- Los secretos se redactan en `Claim`, `RiskFacts`, `branch` y `last_commit_subject` antes de entrar a la ficha; cubre `Bearer` aislado y entre comillas, claves compuestas y flags CLI. La caché persiste esa misma ficha ya redactada.
- La huella depende solo de HEAD, `dirty`, manifiestos, README, LICENSE, entradas y CI; ignora cambios en archivos citados por otras secciones y en señuelos `README.cache`.
- `repo_id` es la ruta canónica con `/`, sin `..` ni prefijo `\\?\` de Windows.
- `GitProvider::new` acepta subdirectorios del worktree; `status` usa los flags comunes, falla si git falla y trata la salida como bytes; los errores de refs inválidas no ecoan la ref; el binario git se resuelve a ruta absoluta desde entradas absolutas de `PATH`, sin usar el directorio actual, y `LUPA_GIT_BIN` admite nombre simple o ruta absoluta.
- Los manifiestos con número de línea inexistente se descartan; la licencia también se detecta en `package.json`; los lockfiles no UTF-8 siguen contando como evidencia.
- `repo_id` también normaliza rutas UNC de Windows a `//server/share`.
- La caché guarda la ficha en `<data_dir>/cache/radar/<fingerprint>.json` con un índice por repo; la segunda visita no vuelve a extraer. Antes de servir valida que el fingerprint sea 64 hex minúsculas, que la ruta quede dentro de `cache/radar`, que `repo_id` y todos los `GitFacts` coincidan, que la huella recalculada sea igual y que la ficha esté redactada; si el contenido cambió, recalcula. Los JSON inválidos producen mensajes fijos sin eco del contenido y un error de I/O no reparable se propaga sin extraer.
- `RadarCard::redacted()` sanea toda evidencia (claims, riesgos, manifiestos y carpetas), descarta citas no verificables, fuerza `from_cache = false` al reconstruir y guarda el índice con los `GitFacts` autoritativos leídos al inicio.
- La extracción y la huella propagan errores de lectura: un repo ilegible o un archivo citado que no se puede leer hacen fallar la operación, y los errores por rutas inseguras no repiten la ruta.
- `src/repo.rs` es la única fuente de la identidad del repo; `radar` y `cache` la comparten.
- El panel del hito 1 muestra la ficha y el menú `[1][2][3][q][r]`; `[1][2][3]` imprimen el mensaje de hito y salen con código 0, `[q]` sale con código 0, `[r]` redibuja y sigue esperando tecla, y cualquier otra tecla se ignora. Ninguna opción lanza IA ni toca el repo.
- La vista web local sirve `GET /` solo en `127.0.0.1` y solo con Host `localhost` o `127.0.0.1` (con o sin el puerto enlazado real); con `--port 0` se compara con el puerto elegido por el sistema, no con `0`. Otro Host responde 403 con `forbidden\n` y sin HTML del Radar. Muestra `<h1>Radar`, citas `archivo:línea`, `data-cache="miss"` en la primera visita y `data-cache="hit"` en la segunda, con huella de 64 hex; el puerto `0` imprime el real en `listening on 127.0.0.1:<puerto>` con `writeln!` y `flush`.
- Cada GET pasa por `cache::load_or_build`: revalida git, huella y redacción, y no hay ficha en memoria entre peticiones. Un cambio en `README.md` cambia la huella en el siguiente GET; la segunda visita sin cambios sigue marcando `data-cache="hit"` porque sirve la caché en disco validada.
- Todas las respuestas, incluidas las de error, llevan `X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY` y `Content-Security-Policy: default-src 'none'; style-src 'unsafe-inline'; base-uri 'none'; frame-ancestors 'none'`.
- `parse_request` exige CRLF en la línea de petición: una línea con solo LF responde 400. El Host se lee solo antes de `\r\n\r\n`. La lectura total de la petición tiene plazo de 500 ms, con 100 ms por lectura; las peticiones grandes siguen dando 431 y se drenan con presupuesto total de 200 ms para no bloquear el siguiente GET.
- La prueba manual real con `--port 0` registró STATUS1=200, HAS_RADAR=True, HAS_CITATION=True, CACHE1_MISS=True, CACHE2_HIT=True, FINGERPRINT_CHANGED=True, CSP=default-src 'none'; style-src 'unsafe-inline'; base-uri 'none'; frame-ancestors 'none', NOSNIFF=nosniff, FRAME=DENY, BAD_HOST_403=True, NO_RADAR_IN_403=True, GOOD_HOST_200=True y PROC_STOPPED=True.
- `serve` propaga el error de `accept` y los fallos de I/O de `shutdown` y `drain`; si falla la atención de una conexión, escribe `error al atender la conexión` en stderr, sin rutas ni detalles del repo. En la ruta crítica del servidor web no quedan `let _ = `; fuera de ella quedan en `src/evidence.rs`, `src/main.rs` (flush del panel) y en helpers de test y limpieza de procesos.
- El servidor devuelve 405 con `Allow: GET` para otros métodos, 404 sin devolver el archivo canario para rutas desconocidas y mensajes fijos para 400 y 500 sin datos del repo.
- El HTML no contiene `<script>`, `@import`, `fetch(`, `http://` ni `https://`; el texto y las citas del repo se escapan antes de interpolarse, y una licencia vacía no imprime «no lo sé».
- `--data-dir` debe quedar fuera del repo: si queda dentro, error de configuración con código 4 y el directorio no se crea. Servir la ficha no escribe dentro del repo (test con snapshot).

- El dossier compacto respeta el presupuesto de 12000 caracteres contados como caracteres (no bytes), usa la redacción central, sanea las rutas de citas y descarta citas sin línea o con línea 0.
- El validador estricto convierte en `no lo sé` toda afirmación sin cita verificable, con traversal, con línea inexistente o cuyo texto no comparte una palabra de 4+ caracteres con la línea citada; conserva las citas de directorio sin línea de D-17 y redacta el texto conservado.
- El cliente Ollama acepta solo `http://127.0.0.1:11434`, modelo `llama3.2` y prompt `v1`; el dossier viaja como valor JSON, nunca como instrucción. La respuesta se limita a 1.000.000 bytes, exige `HTTP/1.1 200 OK` con `Content-Length` exacto y aplica un único plazo de 30 s compartido por conectar, escribir y leer, con el tiempo restante recalculado en cada fase y lectura. Los errores son fijos y no repiten rutas, canary ni datos del repo; sin Ollama devuelve `servidor Ollama no disponible\n` y no escribe archivos.

## Huecos conocidos

- Cobertura numérica no medida: `cargo llvm-cov` no está instalado.
- Auditoría de dependencias no ejecutada: `cargo audit` no está instalado.
- La TUI con `ratatui` sigue sin implementarse: está prevista para el hito 3. El panel por líneas de S-006 está en verde.
- Escrituras de caché sin lock ni rename atómico, y TOCTOU entre validar y leer: aceptadas para uso local monoproceso; las fichas se validan cruzadamente antes de servirse.
- La redacción cubre secretos con keyword o `Bearer`; formatos sin keyword (`ghp_…`, PEM, JWT) quedan fuera del modelo de amenazas.
- PR de S-021: NO EJECUTADO (`gh` no instalado); el push sí se hizo y `main`/`origin/main` están en `a1df0b7`. Cobertura y auditoría de la vista web siguen sin ejecutarse por las herramientas no instaladas indicadas arriba.
- Sin `clap`: el parseo de CLI sigue siendo manual, ahora con `env::args_os()` y `parse_args_from`; el caso no UTF-8 quedó cubierto por test.
- Los helpers de snapshot (`tests/support/snapshot.rs`) silencian errores de lectura: `read_dir`, `file_type` y `read` se omiten si fallan, en vez de fallar el test.
- Alcance de esta evidencia: hito 1 publicado en `a1df0b7`; hito 2 con commits locales hasta `41afaa7` sin push. La verificación manual del hito 1 se registró tras `1bf1ae8`. `cargo llvm-cov`, `cargo audit` y `gh` siguen NO EJECUTADOS.
