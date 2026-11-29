# Memoria del proyecto — lupa

Este archivo existe para que una futura sesion pueda retomar sin repetir el contexto.

## Que es

Herramienta local en Rust para entender repos desconocidos (Radar) y revisar cambios (Lupa).
IA local con Ollama, modo estricto con citas, sin frontend, sin auto-fix.

## Estado al 2026-11-29

- Solo documentos .md creados. No hay `Cargo.toml`, ni codigo, ni repo git inicializado.
- Blueprint del planner volcado en `docs/plan.md`.
- MVP y backlog definidos en `docs/mvp.md` y `docs/backlog.md`.

## Decisiones fijas

1. Ollama local, sin proveedores remotos.
2. IA solo lectura/opinion; nunca escribe, commit ni push.
3. Radar determinista funciona sin IA.
4. Cada afirmacion de la IA cita un archivo o pasa a «no lo sé».
5. Backend puro; sin diseno frontend (ADR 0005).
6. Git via CLI, refs validados, sin shell.
7. TDD con evidencia RED/GREEN en `docs/tdd-evidence.md`.

## Proximo paso exacto

Ejecutar el Ciclo TDD #1 de `docs/tasks.md`: crear repo demo, escribir
`tests/integration/radar_deterministic.rs`, dejarlo en ROJO y hacer el checkpoint.

## Convenciones

- Español en documentacion y respuestas.
- Comandos en PowerShell, rutas con `/` en los documentos.
- Un commit por etapa TDD: test, fix, refactor.
- Antes de commit: fmt, clippy, tests, cobertura y revision de seguridad.