# S-001 — Extraer manifiestos, licencia y punto de entrada con cita

## Historia

Como usuario, quiero que `lupa` detecte el lenguaje, la licencia y el punto de entrada
de un repo desconocido, para saber de qué va sin abrir todos los archivos.

## Criterios de aceptación

- Dado un repo con `Cargo.toml`, la ficha dice `Rust` y cita `Cargo.toml:1`.
- Dado `LICENSE` con MIT, la ficha dice `MIT` y cita `LICENSE:1`.
- Dado `src/main.rs`, la ficha lo marca como entrada y cita `src/main.rs:1`.
- Si no hay evidencia, el campo queda vacío o marca «no lo sé»; nunca se inventa.

## Reglas

Ver apartados 3, 4 y 5 de `docs/ficha-spec.md`.

## Tests

- `radar_card_detects_rust_manifest_license_entrypoint_and_start_commands`.

## Estado

GREEN. Evidencia en `docs/tdd-evidence.md`.