# lupa

Copiloto local de revisión de código, construido en Rust, pensado para uso diario.

## Idea en dos lentes

- **Radar** (gran angular): entrás a un repo cualquiera y te dice de qué va, leyendo solo los archivos clave.
- **Lupa** (zoom): revisás un cambio concreto: commits, diferencias, hallazgos.

## Estado actual

Código Rust y repo Git locales creados el 2026-11-29. La librería del Radar determinista del hito 1 construye una ficha con evidencia, la redacta, la guarda en caché por huella y valida repo, git y huella antes de reutilizarla; los tests de integración cubren ese flujo. El ejecutable `lupa` acepta `--repo`, abre un panel por líneas con el menú [1][2][3][q][r] y también puede servir la ficha en el navegador local con `--serve`; [1][2][3] solo avisan de su hito. El despacho de subcomandos (`radar`, `commits`, `diff`, `review`, `doctor`) sigue sin implementarse en `src/main.rs`; queda para el hito 2. La TUI con ratatui no está implementada.
El blueprint técnico fue generado por el agente `planner` de ECC y está volcado en `docs/plan.md`.

Estado verificado: `cargo test --all-targets` → exit 0, 26 passed, 0 failed; `cargo fmt --all -- --check` y `cargo clippy --all-targets -- -D warnings` → exit 0. Prueba manual real con `--port 0`: primer GET 200 con Radar y cita, `CACHE1_MISS=True`, `CACHE2_HIT=True` y `FINGERPRINT_CHANGED=True` al cambiar el repo; Host inválido 403 sin Radar y Host válido 200; cabeceras `nosniff`, `DENY` y CSP fija; el proceso se detuvo. El binario git se resuelve a ruta absoluta, todo texto publicable se redacta, las citas y rutas inválidas se descartan y la ficha cacheada solo se reutiliza si coinciden repo, git, contenido y redacción. Los errores de lectura se propagan en vez de producir fichas parciales. La cobertura numérica no está medida porque `cargo llvm-cov` no está instalado. `cargo audit` tampoco está instalado: auditoría NO EJECUTADA. `gh` no está instalado: sin PR. El cierre de S-021 tiene 17 commits de código, de `a5d3baa` a `1bf1ae8`, y el commit documental final `a1df0b7` se publicó en `origin/main`; `HEAD`, `main` y el remoto coinciden en `a1df0b7a9735290bcdf463cb313bf847eb55339a`.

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

## Ver el Radar en el navegador (hito 1)

Con el binario `lupa` compilado:

```powershell
lupa --repo C:/Users/jonat/Documents/rust/lupa --serve --port 0
```

El proceso imprime `listening on 127.0.0.1:<puerto>` con `writeln!` y `flush`; abra esa dirección con el puerto real en el navegador. Solo se acepta un Host local (`localhost` o `127.0.0.1`, con o sin el puerto enlazado real); con `--port 0` se compara con el puerto elegido por el sistema, no con `0`. Otro Host responde 403 sin HTML del Radar. Todas las respuestas llevan las cabeceras fijas `nosniff`, `DENY` y la CSP definida en la historia. La página muestra la ficha Radar con citas `archivo:línea`, sin IA y sin red remota. Cada GET revalida la ficha, así que un cambio del repo se ve en el siguiente GET. Las peticiones lentas se cortan con plazo total de 500 ms y plazo por lectura de 100 ms. El contrato está en `stories/S-021-serve-radar-web.md`.

## Diseño y presentación

La regla inicial era **100% backend/sistemas**, con panel de terminal y sin decisiones de frontend: está en `docs/adr/0005-backend-only-sin-frontend.md`. El usuario decidió después ver el Radar en navegador local y fijó el diseño visual de esa vista; `docs/adr/0006-web-local-radar.md` deja el ADR 0005 superado **solo en la capa de presentación**. El resto del producto sigue igual: Radar sin IA, sin red remota y sin nuevas decisiones de diseño visual más allá de la fijada por el usuario. `docs/AGENTS.md` sigue indicando no invocar skills de diseño frontend hasta que el usuario lo pida.