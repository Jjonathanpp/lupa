# S-004 — Detectar tests, CI y riesgos simples

## Historia

Como usuario, quiero ver señales de salud y riesgos simples, para saber por dónde
empezar y qué olor raro tiene el repo antes de leerlo.

## Criterios de aceptación

- `tests/` se detecta y se cita como `tests` (los directorios no llevan línea).
- `.github/workflows/ci.yml` se detecta como CI y se cita en `:1`.
- El TODO del repo demo se reporta con cita `README.md:11` y severidad `info`.
- `Cargo.lock` presente no se reporta como riesgo; ausente sí, con severidad `warn`.
- Las exclusiones de `docs/ficha-spec.md` se respetan: `target/` y binarios no generan TODOs.

## Tests

- `radar_card_detects_tests_ci_and_simple_risks`.

## Estado

GREEN. Evidencia en `docs/tdd-evidence.md`.