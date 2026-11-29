# S-003 — Inferir comandos de arranque

## Historia

Como usuario, quiero ver cómo se corre el repo, para no tener que buscarlo en el README.

## Criterios de aceptación

- `cargo run` aparece como comando de arranque con cita `README.md:6`.
- Si el README no aporta comandos, se usa el default del manifiesto y se cita el manifiesto.
- Máximo 3 comandos; si hay más, se trunca con `+N más`.
- Si no hay evidencia, el campo queda vacío y el render dice «no lo sé».

## Reglas

Ver apartado 6 de `docs/ficha-spec.md`.

## Tests

- Compartido con S-001: `radar_card_detects_rust_manifest_license_entrypoint_and_start_commands`.

## Estado

GREEN. Evidencia en `docs/tdd-evidence.md`.