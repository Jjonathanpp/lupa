# lupa

Copiloto local de revisión de código, construido en Rust, pensado para uso diario.

## Idea en dos lentes

- **Radar** (gran angular): entrás a un repo cualquiera y te dice de qué va, leyendo solo los archivos clave.
- **Lupa** (zoom): revisás un cambio concreto: commits, diferencias, hallazgos.

## Estado actual

Código Rust y repo Git locales creados el 2026-11-29. La librería del Radar determinista del hito 1 construye una ficha con evidencia, la redacta, la guarda en caché por huella y valida repo, git y huella antes de reutilizarla; los tests de integración cubren ese flujo. El ejecutable `lupa` acepta `--repo`, abre un panel por líneas con el menú [1][2][3][q][r] y también puede servir la ficha en el navegador local con `--serve`; [1][2][3] solo avisan de su hito. El despacho de subcomandos (`radar`, `commits`, `diff`, `review`, `doctor`) sigue sin implementarse en `src/main.rs`; queda para hitos posteriores. La TUI con ratatui no está implementada.
El blueprint técnico fue generado por el agente `planner` de ECC y está volcado en `docs/plan.md`.

Verificación registrada del hito 1: `cargo test --all-targets` → exit 0, 26 passed, 0 failed; `cargo fmt --all -- --check` y `cargo clippy --all-targets -- -D warnings` → exit 0. Esa verificación del hito 1 no cubre el cableado final del hito 2; la verificación final del hito 2 se registra en la sección siguiente. Prueba manual real con `--port 0`: primer GET 200 con Radar y cita, `CACHE1_MISS=True`, `CACHE2_HIT=True` y `FINGERPRINT_CHANGED=True` al cambiar el repo; Host inválido 403 sin Radar y Host válido 200; cabeceras `nosniff`, `DENY` y CSP fija; el proceso se detuvo. El binario git se resuelve a ruta absoluta, todo texto publicable se redacta, las citas y rutas inválidas se descartan y la ficha cacheada solo se reutiliza si coinciden repo, git, contenido y redacción. Los errores de lectura se propagan en vez de producir fichas parciales. La cobertura numérica no está medida porque `cargo llvm-cov` no está instalado. `cargo audit` tampoco está instalado: auditoría NO EJECUTADA. `gh` no está instalado: sin PR. El cierre de S-021 tuvo 17 commits de código, de `a5d3baa` a `1bf1ae8`, y el commit documental final `a1df0b7` se publicó en `origin/main`; en ese momento `HEAD`, `main` y el remoto coincidían en `a1df0b7a9735290bcdf463cb313bf847eb55339a`.

## Estado de la explicación local (hito 2)

Ya está en la librería, todavía no en la app:

- Dossier compacto y redactado, con límite de 12.000 caracteres (S-007).
- Cliente Ollama local: solo `http://127.0.0.1:11434`, modelo `llama3.2`, prompt `v1` y plazo total de 30 s (S-008).
- Validador estricto en la librería: las afirmaciones sin cita pasan a «no lo sé» (S-009).
- Consentimiento obligatorio: `Consent::for_dossier` queda ligado al dossier y se exige antes de enviar o de leer la caché (S-011).
- Caché de explicación (S-010): texto guardado en `<data_dir>/cache/explanation/<clave>.txt`. La clave es sha256 de prefijo + huella del repo + dossier + modelo + versión del prompt, con longitudes big-endian y salida hex minúsculo de 64. Un acierto no envía el dossier; un fallo de caché devuelve `caché no disponible\n` y nunca se convierte en envío. Antes de crear o abrir archivos, `ensure_plain_directory` y `ensure_cache_directories` validan `cache` y `cache/explanation` antes y después de `create_dir_all`: rechazan enlaces y junctions para que lectura y escritura no salgan de `<data_dir>`. `read_explanation_file` mide con `fs::metadata` antes de `fs::read` y vuelve a comprobar el tamaño leído; el límite sigue siendo 1.000.000 bytes y el error fijo es `caché corrupta: explicación inválida`. El contrato Windows `explanation_cache_rejects_junction_at_second_level` de `443da6a` cubre también un junction en `data/cache/explanation` para `load` y `save` y comprueba que no se sobrescribe el destino; `explanation_cache_contract` → 13/13.

Límites reales:

- `src/main.rs` sigue en las rutas del hito 1 (`--repo` y `--serve`, con puerto y directorio de datos) y no llama a `explain` ni a `explain_cached`. La web sigue sirviendo solo el Radar. Todavía no se puede pedir una explicación desde la CLI ni desde un botón de la web.
- `explain_cached` no llama todavía al validador estricto; `src/strict.rs` existe como módulo de librería.
- Push pendiente: `origin/main` está en `a1df0b7a9735290bcdf463cb313bf847eb55339a`; el cierre de código quedó en `443da6a15be585620d23eff5e1028a325f8cfec0`, con 24 commits de código (`d40c26f` a `443da6a`) y un commit documental posterior local. El push del hito 2 no está autorizado.
- NO EJECUTADOS: cobertura numérica (`cargo llvm-cov` no instalado), `cargo audit` (no instalado), PR (`gh` no instalado) y prueba real end-to-end con `ollama` (no instalado). La verificación final en `443da6a` sí se ejecutó: `cargo test --all-targets` → exit 0, 145 passed / 0 failed en 22 bloques; `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` y `git diff --check` → exit 0, solo avisos LF→CRLF. El escaneo de secretos solo encontró `sk-live-SECRETVALUE`, una cadena sintética en `src/redaction.rs`. Las revisiones finales de `ce79efc` ya están hechas: Rust con ADVERTENCIA, sin CRITICAL/HIGH, con los 2 HIGH previos cerrados; seguridad con riesgo BAJO, sin hallazgos abiertos ni regresiones de consentimiento, envío tras fallo de caché, filtrado de errores ni llamadas remotas nuevas. Queda la ventana TOCTOU local como deuda aceptada: se validan rutas, no handles.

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