# Evidencia TDD — lupa

Plantilla y registro. Cada hito debe dejar constancia real de RED y GREEN.
Si un comando no se ejecutó, se escribe `No ejecutado`. Nunca se inventa un resultado.
Los nombres de test por historia están en `docs/backlog.md`.

## Plantilla por historia

```markdown
### S-XXX — título

- Source plan: docs/plan.md + docs/ficha-spec.md + docs/decisiones.md
- Test target: ruta::nombre_del_test
- RED: comando ejecutado y motivo del fallo.
- GREEN: comando ejecutado y resultado.
- REFACTOR: qué cambió y qué comandos siguen en verde.
- Garantías: qué queda probado.
```

## Registro — Hito 1

| Historia | Test | RED | GREEN | Refactor | Estado |
|---|---|---|---|---|---|
| S-001 | `radar_card_detects_rust_manifest_license_entrypoint_and_start_commands` | No ejecutado | No ejecutado | No ejecutado | No iniciada |
| S-002 | `radar_card_includes_git_facts` | No ejecutado | No ejecutado | No ejecutado | No iniciada |
| S-003 | test de S-001 (comparte ficha) | No ejecutado | No ejecutado | No ejecutado | No iniciada |
| S-004 | `radar_card_detects_tests_ci_and_simple_risks` | No ejecutado | No ejecutado | No ejecutado | No iniciada |
| S-005 | `second_visit_uses_cache_without_reextracting` | No ejecutado | No ejecutado | No ejecutado | No iniciada |
| S-006 | `startup_panel_shows_radar_and_unavailable_menu_message` | No ejecutado | No ejecutado | No ejecutado | No iniciada |

## Registro — Hitos 2 a 6

Los tests ya están nombrados en `docs/backlog.md`. Esta tabla se completa cuando
cada hito se ejecuta; hasta entonces todas las celdas son `No ejecutado`.