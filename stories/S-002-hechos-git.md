# S-002 — Extraer hechos de git

## Historia

Como usuario, quiero ver rama, HEAD, último commit, cantidad de commits y si hay
cambios sin guardar, para saber en qué estado está el repo sin ejecutar git a mano.

## Criterios de aceptación

- Rama `feature` detectada desde `rev-parse --abbrev-ref HEAD`.
- HEAD completo y sus 7 primeros caracteres disponibles.
- Último commit igual a `add change` en el repo demo.
- `commit_count = 2`, calculado con `rev-list --count HEAD` (no `--all`).
- `dirty = false` justo después del segundo commit; `true` si se modifica un archivo.
- Si no hay HEAD: error claro, sin stack trace.

## Comandos y parseo

Ver tabla del apartado 8 de `docs/ficha-spec.md`.

## Tests

- `radar_card_includes_git_facts`.

## Estado

GREEN. Evidencia en `docs/tdd-evidence.md`.