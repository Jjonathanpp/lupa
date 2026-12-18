# lupa

Copiloto local de revisión de código, construido en Rust, pensado para uso diario.

## Idea en dos lentes

- **Radar** (gran angular): entrás a un repo cualquiera y te dice de qué va, leyendo solo los archivos clave.
- **Lupa** (zoom): revisás un cambio concreto: commits, diferencias, hallazgos.

## Estado actual

Código Rust y repo Git locales creados el 2026-11-29. La librería del Radar determinista del hito 1 construye una ficha con evidencia, la redacta, la guarda en caché por huella y valida repo, git y huella antes de reutilizarla; los tests de integración cubren ese flujo. El ejecutable `lupa` acepta `--repo`, abre un panel por líneas con el menú [1][2][3][q][r], puede servir la web local con `--serve` (Radar, historial, resumen PR y explicación con consentimiento) y puede pedir la explicación local con `--explain --yes` (ver la sección del hito 2); en el panel, [1] explica con IA tras confirmar con `s`, [2] lista commits y [3] compara dos refs, y cada opción vuelve al menú. La CLI ya expone los subcomandos `radar`, `doctor`, `commits`, `compare`, `diff`, `checks`, `review`, `export` y `history` (ver la sección Demo); la TUI con ratatui no está implementada.
El blueprint técnico fue generado por el agente `planner` de ECC y está volcado en `docs/plan.md`.

Verificación registrada del hito 1: `cargo test --all-targets` → exit 0, 26 passed, 0 failed; `cargo fmt --all -- --check` y `cargo clippy --all-targets -- -D warnings` → exit 0. Esa verificación del hito 1 no cubre el cableado final del hito 2; la verificación final del hito 2 se registra en la sección siguiente. Prueba manual real con `--port 0`: primer GET 200 con Radar y cita, `CACHE1_MISS=True`, `CACHE2_HIT=True` y `FINGERPRINT_CHANGED=True` al cambiar el repo; Host inválido 403 sin Radar y Host válido 200; cabeceras `nosniff`, `DENY` y CSP fija; el proceso se detuvo. El binario git se resuelve a ruta absoluta, todo texto publicable se redacta, las citas y rutas inválidas se descartan y la ficha cacheada solo se reutiliza si coinciden repo, git, contenido y redacción; un symlink o junction en `cache`, `cache/radar` o `cache/radar/latest` se rechaza con `caché no disponible` y nunca se escribe fuera de `<data_dir>`; las hojas se escriben con `write_atomic`, que reemplaza el enlace en vez de seguirlo. Los errores de lectura se propagan en vez de producir fichas parciales. La cobertura numérica no está medida porque `cargo llvm-cov` no está instalado. `cargo audit` tampoco está instalado: auditoría NO EJECUTADA. `gh` no está instalado: sin PR. El cierre de S-021 tuvo 17 commits de código, de `a5d3baa` a `1bf1ae8`, y el commit documental final `a1df0b7` se publicó en `origin/main`; en ese momento `HEAD`, `main` y el remoto coincidían en `a1df0b7a9735290bcdf463cb313bf847eb55339a`.

## Estado de la explicación local (hito 2)

La librería del hito 2 sigue igual y la CLI ya la expone:

- Dossier compacto y redactado, con límite de 12.000 caracteres (S-007).
- Cliente FreeLLMAPI local: solo `http://127.0.0.1:31415`, modelo `auto`, prompt `v2` y plazo total de 120 s (S-008). La API key se lee de `LUPA_FREELLMAPI_KEY`; nunca se guarda en el repo.
- Validador estricto en la librería: las afirmaciones sin cita pasan a «no lo sé» (S-009).
- Consentimiento obligatorio: `Consent::for_dossier` queda ligado al dossier y se exige antes de enviar o de leer la caché (S-011).
- Caché de explicación (S-010): texto guardado en `<data_dir>/cache/explanation/<clave>.txt`. La clave es sha256 de prefijo + huella del repo + dossier + modelo + versión del prompt, con longitudes big-endian y salida hex minúsculo de 64. Un acierto no envía el dossier; un fallo de caché devuelve `caché no disponible\n` y nunca se convierte en envío. Antes de crear o abrir archivos, `ensure_plain_directory` y `ensure_cache_directories` validan `cache` y `cache/explanation` antes y después de `create_dir_all`: rechazan enlaces y junctions para que lectura y escritura no salgan de `<data_dir>`. `read_explanation_file` mide con `fs::metadata` antes de `fs::read` y vuelve a comprobar el tamaño leído; el límite sigue siendo 1.000.000 bytes y el error fijo es `caché corrupta: explicación inválida`. El contrato Windows `explanation_cache_rejects_junction_at_second_level` de `443da6a` cubre también un junction en `data/cache/explanation` para `load` y `save` y comprueba que no se sobrescribe el destino; `explanation_cache_contract` → 13/13.

### Pedir la explicación por CLI

```powershell
lupa --repo C:/Users/jonat/Documents/rust/lupa --explain --yes
```

- Sin `--yes` imprime `consentimiento requerido\n` en stderr y sale con 1; no se envía nada.
- Con `--yes`, arma el dossier, consulta la caché y, si no hay acierto, llama a FreeLLMAPI local. Imprime el texto validado en stdout. Ese `--yes` es el consentimiento del dossier: implica aceptar que FreeLLMAPI lo enrute a proveedores gratuitos de terceros, no solo que se use un servicio en loopback.
- `--data-dir <ruta>` elige el directorio de datos. Sin esa opción se usa `LUPA_DATA_DIR` y, si tampoco está, el directorio de plataforma; si no hay ninguno, falla con código 4 y no inventa una ruta dentro del repo.
- Errores fijos: `servidor de IA local no disponible\n` si el transporte local falla o la respuesta no es utilizable, `falta la API key de FreeLLMAPI (LUPA_FREELLMAPI_KEY)\n` si hay que enviar y no hay clave (un acierto de caché no lee la clave), y `caché no disponible\n` si la caché falla o no se puede usar; un fallo de caché no dispara el envío.
- Un `--data-dir` dentro del repo se rechaza con código 4 y `configuración inválida: el directorio de datos no puede estar dentro del repo`; no se crea el directorio.
- La explicación pasa por `strict::validate_text`: cada línea cuya cita no se puede verificar (ruta segura, línea existente y al menos una palabra compartida de 4+ caracteres que no sea stopword) se convierte en `no lo sé`. Solo se acepta una cita, al final de la línea, con puntuación final tolerada; la cita se redacta antes de imprimirse y una respuesta vacía se convierte en `no lo sé`.

Límites reales:

- La explicación se puede pedir por CLI (`--explain --yes`), desde el panel (tecla `1` y confirmar con `s`) o desde la web en `/explicar` con vista previa del dossier redactado, token anti-falsificación y consentimiento explícito mediante casilla y `POST`; sin `--yes` o sin casilla no se envía nada. La CLI registra la explicación validada en el ledger.
- `explain_cached` no valida el texto: la caché guarda el texto crudo del modelo y `run_explain` aplica `strict::validate_text` al leer. Por eso una entrada cacheada se vuelve a validar en cada ejecución, y la validación no forma parte de la clave de caché.
- Hitos 1 a 6 publicados en `origin/main`; el último commit de código es `d35022c`. La migración a FreeLLMAPI y el fix del parser de diff también están publicados.
- Privacidad: FreeLLMAPI corre en `127.0.0.1`, pero enruta el dossier a proveedores gratuitos de terceros. El dossier ya va redactado y limitado a 12.000 caracteres, y el consentimiento sigue siendo obligatorio; aun así, el contenido seleccionado del repo sale de esta máquina. FreeLLMAPI solo funciona con la app abierta en esta PC, la latencia y disponibilidad de los modelos gratis varían y el cupo es compartido con OpenCode.
- Verificación de la migración a FreeLLMAPI: `cargo test --all-targets` → exit 0, 182 passed / 0 failed en 26 bloques; `cargo fmt --all -- --check` y `cargo clippy --all-targets -- -D warnings` → exit 0. Se ejecutó con `CARGO_TARGET_DIR` alterno porque otro proceso mantenía bloqueado `target\debug\lupa.exe`. Prueba real con la app FreeLLMAPI abierta: `lupa --repo . --explain --yes` → exit 0 en 11,1 s, respuesta cacheada y `strict::validate_text` la redujo a `no lo sé` porque el modelo gratuito no citó.
- NO EJECUTADOS: cobertura numérica (`cargo llvm-cov` no instalado), `cargo audit` (no instalado) y PR (`gh` no instalado). La prueba real con FreeLLMAPI sí se ejecutó; la antigua prueba con `ollama` nunca se hizo porque no estaba instalado. La verificación final en `443da6a` sí se ejecutó: `cargo test --all-targets` → exit 0, 145 passed / 0 failed en 22 bloques; `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` y `git diff --check` → exit 0, solo avisos LF→CRLF. El escaneo de secretos solo encontró `sk-live-SECRETVALUE`, una cadena sintética en `src/redaction.rs`. Las revisiones finales de `ce79efc` ya están hechas: Rust con ADVERTENCIA, sin CRITICAL/HIGH, con los 2 HIGH previos cerrados; seguridad con riesgo BAJO, sin hallazgos abiertos ni regresiones de consentimiento, envío tras fallo de caché, filtrado de errores ni llamadas remotas nuevas. Queda la ventana TOCTOU local como deuda aceptada: se validan rutas, no handles.

## Demo

Con el binario compilado, desde cualquier repo Git:

```powershell
lupa doctor --repo C:/ruta/al/repo
lupa radar --repo C:/ruta/al/repo
lupa commits --repo C:/ruta/al/repo
lupa compare --repo C:/ruta/al/repo --from base --to HEAD
lupa diff --repo C:/ruta/al/repo --from base --to HEAD
lupa checks --repo C:/ruta/al/repo --from base --to HEAD
lupa review --repo C:/ruta/al/repo --from base --to HEAD
lupa review --repo C:/ruta/al/repo --from base --to HEAD --yes
lupa export --repo C:/ruta/al/repo --from base --to HEAD
lupa history --repo C:/ruta/al/repo
```

- `doctor` comprueba git y el repo, que FreeLLMAPI responda en `127.0.0.1:31415` y que exista `LUPA_FREELLMAPI_KEY`; imprime `[ok]` o `[falta]` con la forma de arreglarlo y sale con 0 solo si todo está listo. No envía nada ni imprime la clave.
- `radar` imprime la ficha en texto, con las mismas líneas citadas y redactadas que el dossier, y sale. Acepta `--data-dir` porque usa la caché del Radar; `export` y `history` también lo aceptan porque escriben o leen el ledger fuera del repo.
- `commits` lista `hash corto + asunto` en orden.
- `compare` lista los archivos cambiados entre dos refs validadas con `git rev-parse`.
- `diff` publica el diff unificado ya redactado; el texto crudo solo se usa para analizar.
- `checks` aplica reglas fijas (secreto, TODO/FIXME, archivo grande, lockfile faltante).
- `review` imprime los hallazgos deterministas. Sin `--yes` no abre la red y avisa que la revisión IA fue omitida; con `--yes` envía el dossier redactado al modelo local y valida cada cita. Si el modelo no responde, el comando sigue con exit 0 y avisa que la IA no está disponible.
- `export` imprime el resumen PR determinista en Markdown (commits, archivos, hallazgos y plan de pruebas) y agrega una entrada `export` redactada al ledger. Los refs inválidos salen con código 2 sin escribir el ledger.
- `history` lista el ledger más reciente primero con el formato `[acción] detalle`; si no hay actividad imprime `sin actividad todavía` y no crea el archivo.

La evidencia RED/GREEN de cada historia, con los comandos exactos y los commits, está publicada en [docs/tdd-evidence.md](docs/tdd-evidence.md).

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

### Web local multipágina (2026-12-15)

La web sin JS expone ahora cuatro vistas autocontenidas bajo el mismo servidor loopback:

- `GET /`: Radar con cache hit/miss, huella y citas.
- `GET /historial`: ledger local más reciente primero, redactado y con contadores; vacío no crea archivo.
- `GET /resumen?from=<ref>&to=<ref>`: formulario GET y vista previa del Markdown PR determinista; registra una entrada `export` redactada solo si el rango es válido.
- `GET /explicar`: vista previa del dossier redactado con huella, token derivado de huella+dossier y formulario `POST` con casilla de consentimiento obligatoria. `POST /explicar` valida consentimiento, token y huella antes de leer caché o llamar a FreeLLMAPI; si el repo cambió responde 409 y muestra la vista actualizada. El resultado se valida con citas estrictas y se registra como `explain` en el ledger.

Todas las respuestas mantienen `nosniff`, `DENY` y CSP `default-src 'none'; style-src 'unsafe-inline'; form-action 'self'; base-uri 'none'; frame-ancestors 'none'`; no hay `<script>`, URLs remotas ni `fetch(`. Los métodos incorrectos, rutas desconocidas, Host inválido y cuerpos mayores a 4096 bytes se rechazan con códigos fijos. Contratos: `tests/web_contract.rs`, `tests/web_pages_contract.rs` y `tests/web_view_contract.rs`; CLI: `tests/cli_export_history_contract.rs`. Verificación 2026-12-15: `cargo test --all-targets` → exit 0, 239 passed / 0 failed en 47 bloques; `cargo fmt --all -- --check` y `cargo clippy --all-targets -- -D warnings` → exit 0. Cobertura numérica, `cargo audit` y PR siguen NO EJECUTADOS por herramientas no instaladas; los cambios quedan sin commit.

## Diseño y presentación

La regla inicial era **100% backend/sistemas**, con panel de terminal y sin decisiones de frontend: está en `docs/adr/0005-backend-only-sin-frontend.md`. El usuario decidió después ver el Radar en navegador local y fijó el diseño visual de esa vista; `docs/adr/0006-web-local-radar.md` deja el ADR 0005 superado **solo en la capa de presentación**. El resto del producto sigue igual: Radar sin IA, sin red remota y sin nuevas decisiones de diseño visual más allá de la fijada por el usuario. `docs/AGENTS.md` sigue indicando no invocar skills de diseño frontend hasta que el usuario lo pida.