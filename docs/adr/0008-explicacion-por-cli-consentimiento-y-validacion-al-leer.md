# ADR 0008 — Explicación por CLI: consentimiento por flag y validación al leer

Fecha: 2026-12-02.

## Contexto

El hito 2 ya tenía dossier, cliente Ollama local, consentimiento ligado al
dossier y caché de explicación (ADR 0007, D-32, D-34, D-49 a D-52), pero solo
se podía usar desde la librería. `src/main.rs` no llamaba a `explain_cached`
y el panel y la web seguían mostrando solo el Radar. `docs/plan.md` describía
un preview del dossier con consentimiento, sin TUI implementada todavía.

Este ADR no reescribe `docs/adr/0007-explicacion-local-consentimiento-y-cache.md`:
mantiene el dossier, el consentimiento ligado y la caché. Solo actualiza el
extremo que 0007 dejó abierto («sin CLI ni botón web»): la CLI ya expone la
explicación; el panel y la web siguen sin hacerlo.

## Decisión

- La explicación se pide por CLI con
  `lupa --repo <ruta> --explain --yes [--data-dir <ruta>]`.
- El consentimiento es el flag `--yes`. Sin él se imprime
  `consentimiento requerido\n` en stderr, no se envía nada y se sale con 1.
  Se rechaza que `--explain` por sí solo cuente como aprobación y `--yes`
  sin `--explain` es un error de configuración con código 4.
- La CLI arma la ficha y el dossier, crea `Consent::for_dossier` y llama a
  `explain_cached`. La caché guarda el texto crudo que devuelve el modelo.
- `strict::validate_text` se aplica en `run_explain` al leer, también cuando
  la respuesta viene de la caché. Cada línea sin cita verificable se convierte
  en `no lo sé`.
- No hay preview interactivo del dossier por ahora: no se imprime el dossier
  ni se pide confirmación en pantalla antes de enviarlo.
- El panel (tecla `1`) y la web no cambian; `--serve` sigue sirviendo solo el
  Radar.
- Las hojas de caché (Radar y explicación) se escriben con
  `cache_guard::write_atomic`: archivo nuevo en el directorio ya validado y
  renombrado encima. Un symlink o enlace duro plantado en la hoja se
  reemplaza, no se sigue, así que la escritura no sale de `<data_dir>`.

## Alternativas rechazadas

- **Preview interactivo del dossier antes de enviar**: rechazado por ahora.
  Exigiría estado de TUI y tests de interacción que el hito 2 no tiene; la TUI
  con ratatui sigue sin implementarse. No se descarta para el hito 3, pero
  requeriría un ADR nuevo.
- **Consentimiento implícito al pasar `--explain`**: rechazado. Pedir la
  explicación no es aprobar que el dossier salga del proceso.
- **Validar antes de guardar en caché**: rechazado. Guardar el texto crudo
  permite revalidar con reglas nuevas sin cambiar la clave, y deja la caché
  como registro de lo que devolvió el modelo. La contrapartida es que el texto
  crudo queda en `<data_dir>`, en la máquina local.
- **Exponer la explicación en la web o en el panel en este paso**: rechazado
  para mantener el alcance del cambio en la CLI y no tocar la vista del Radar.

## Consecuencias

- Positivo: la explicación local es usable sin TUI, el consentimiento es
  explícito y testeable, y la salida siempre pasa por el validador estricto.
- Negativo: quien usa la CLI no ve el dossier antes de enviarlo; `--yes`
  permite automatizar el envío y perder la revisión humana. Los errores son
  fijos (`servidor Ollama no disponible\n`, `caché no disponible\n`) y no
  muestran la causa.
- Verificación: `cargo test --all-targets` → exit 0, 26 bloques `ok`, 0
  fallos; `cargo fmt --all -- --check` y
  `cargo clippy --all-targets -- -D warnings` → exit 0, con
  `CARGO_TARGET_DIR` alterno porque `target\debug\lupa.exe` estaba
  bloqueado. NO EJECUTADOS: `cargo llvm-cov` y `cargo audit` (no
  instalados), prueba real con Ollama (no instalado) y push (no autorizado).
- Evidencia: `0c63a36` (RED), `4cb859b` (GREEN), `19c9e42` (guardas de
  flags después del GREEN, sin RED propio), `96ad4c6`/`ef6ed48` (junction
  del Radar y consentimiento antes de `data_dir`), `c0a737b` (hallazgos de
  la revisión Rust: cita única al final, stopwords, respuesta vacía y error
  de E/S fijo) y `5046ca1`/`9aaa430` (hoja enlazada y escritura atómica).
  Ver `docs/tdd-evidence.md`.

## Nota histórica (2026-12-06)

El cliente Ollama fue reemplazado por FreeLLMAPI en
`docs/adr/0009-freeellmapi-local.md`. La CLI, el consentimiento con `--yes`, la
validación estricta al leer y los errores fijos se mantienen; `servidor Ollama
no disponible` pasa a `servidor de IA local no disponible` y se añade el error
por falta de `LUPA_FREELLMAPI_KEY`.
