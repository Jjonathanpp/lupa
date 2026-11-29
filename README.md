# lupa

Copiloto local de revisión de código, construido en Rust, pensado para uso diario.

## Idea en dos lentes

- **Radar** (gran angular): entrás a un repo cualquiera y te dice de qué va, leyendo solo los archivos clave.
- **Lupa** (zoom): revisás un cambio concreto: commits, diferencias, hallazgos.

## Estado actual

Código Rust y repo Git locales creados el 2026-11-29. La librería del Radar determinista del hito 1 construye una ficha con evidencia, la redacta, la guarda en caché por huella y valida repo, git y huella antes de reutilizarla; los tests de integración cubren ese flujo. El ejecutable `lupa` solo acepta `--repo` y abre un panel por líneas con el menú [1][2][3][q][r]; [1][2][3] solo avisan de su hito. El despacho de subcomandos (`radar`, `doctor`, ...) queda para el hito 2. La TUI con ratatui no está implementada.
El blueprint técnico fue generado por el agente `planner` de ECC y está volcado en `docs/plan.md`.

Estado verificado: `cargo test --all-targets` en verde (64 tests), `cargo fmt --all` aplicado y `cargo fmt --all --check` verificado, y `cargo clippy --all-targets -- -D warnings` en verde. El binario git se resuelve a ruta absoluta, todo texto publicable se redacta, las citas y rutas inválidas se descartan y la ficha cacheada solo se reutiliza si coinciden repo, git, contenido y redacción. Los errores de lectura se propagan en vez de producir fichas parciales. La cobertura numérica no está medida porque `cargo llvm-cov` no está instalado. Los commits están en `main` y el remoto configurado es `origin`.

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