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

## Huecos conocidos

- Cobertura numérica no medida: `cargo llvm-cov` no está instalado.
- Auditoría de dependencias no ejecutada: `cargo audit` no está instalado.
- La TUI con `ratatui` sigue sin implementarse: está prevista para el hito 3. El panel por líneas de S-006 está en verde.
- Escrituras de caché sin lock ni rename atómico, y TOCTOU entre validar y leer: aceptadas para uso local monoproceso; las fichas se validan cruzadamente antes de servirse.
- La redacción cubre secretos con keyword o `Bearer`; formatos sin keyword (`ghp_…`, PEM, JWT) quedan fuera del modelo de amenazas.
