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
| S-005 | `second_visit_uses_cache_without_reextracting` | No ejecutado | No ejecutado | No ejecutado | No iniciada |
| S-006 | `startup_panel_shows_radar_and_unavailable_menu_message` | No ejecutado | No ejecutado | No ejecutado | No iniciada |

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

## Garantías cubiertas por los tests en verde

- La ficha detecta Rust, licencia MIT, entrada `src/main.rs`, arranque, tests, CI y riesgos simples del repo demo.
- Los hechos Git salen de HEAD, con rama, subject y cantidad de commits alcanzables desde HEAD.
- Toda claim publicada tiene evidencia dentro del repo, archivo existente y línea existente.
- Los secretos se redactan en `Claim`, `RiskFacts`, `branch` y `last_commit_subject` antes de entrar a la ficha o a la caché; cubre `Bearer`, claves compuestas y valores entre comillas.
- La huella depende solo de HEAD, `dirty`, manifiestos, README, LICENSE, entradas y CI; ignora cambios en archivos citados por otras secciones y en señuelos `README.cache`.
- `repo_id` es la ruta canónica con `/`, sin `..` ni prefijo `\\?\` de Windows.
- `GitProvider::new` acepta subdirectorios del worktree; `status` usa los flags comunes y falla si git falla; el binario git se resuelve a ruta absoluta desde entradas absolutas de `PATH`, sin usar el directorio actual, y `LUPA_GIT_BIN` admite nombre simple o ruta absoluta.
- Los manifiestos con número de línea inexistente se descartan.
- `repo_id` también normaliza rutas UNC de Windows a `//server/share`.

## Huecos conocidos

- Cobertura numérica no medida: `cargo llvm-cov` no está instalado.
- Auditoría de dependencias no ejecutada: `cargo audit` no está instalado.
- La TUI y la caché del hito 1 aún no están implementadas; sus tests siguen en `No ejecutado`.
