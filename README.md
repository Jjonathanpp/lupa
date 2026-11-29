# lupa

Copiloto local de revisión de código, construido en Rust, pensado para uso diario.

## Idea en dos lentes

- **Radar** (gran angular): entrás a un repo cualquiera y te dice de qué va, leyendo solo los archivos clave.
- **Lupa** (zoom): revisás un cambio concreto: commits, diferencias, hallazgos.

## Estado actual

Notas iniciales creadas el 2026-11-29. **Todavía no hay código ni repo git.**
El blueprint técnico fue generado por el agente `planner` de ECC y está volcado en `docs/plan.md`.

## Mapa de notas

- `docs/product-brief.md` — problema, usuario, valor y no-objetivos.
- `docs/mvp.md` — qué incluye y qué no el primer entregable.
- `docs/plan.md` — arquitectura, fases y riesgos.
- `docs/ficha-spec.md` — especificación ejecutable: schema, reglas y contratos.
- `docs/backlog.md` — épicas e historias priorizadas.
- `docs/tasks.md` — tareas del primer hito y ciclos TDD.
- `docs/decisiones.md` — todas las incógnitas cerradas antes de empezar.
- `docs/notes.md` — notas de trabajo y decisiones fijas.
- `docs/memory.md` — memoria para futuras sesiones.
- `docs/adr/` — decisiones arquitectónicas.
- `docs/agents.md` — qué agente ECC se usa en cada fase.
- `docs/tdd-evidence.md` — plantilla de evidencia RED/GREEN.
- `docs/threat-model.md` — amenazas y mitigaciones.
- `docs/glossary.md` — vocabulario del proyecto.
- `docs/config-example.md` — configuración de ejemplo.
- `stories/` — historias de usuario en formato épica/historia.

## Restricción de diseño vigente

Trabajo **100% backend/sistemas**. No se toman decisiones de frontend ni de diseño visual.
La interfaz será una TUI en terminal como capa de presentación, no como ejercicio de diseño web.
Ver `docs/adr/0005-backend-only-sin-frontend.md`.