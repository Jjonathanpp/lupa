# ADR 0007 — Explicación local con consentimiento y caché

Fecha: 2026-12-01.

## Contexto

El hito 2 necesita explicar un repo sin salir de la máquina ni exponer el dossier.
La ficha Radar ya es determinista y se sirve en navegador local según
`docs/adr/0006-web-local-radar.md`. Para la IA, `docs/adr/0002-ollama-local.md`
fijó Ollama local como único proveedor. La liberación está a medio camino: la
explicación vive en la librería, pero `src/main.rs` no la expone y la web sigue
sirviendo solo el Radar.

## Decisión

- El dossier se construye compacto, redactado y con tope de 12.000 caracteres.
- El envío solo ocurre con `Consent::for_dossier`, ligado al dossier revisado.
  La puerta compartida `ensure_consent` corre antes de validar el endpoint,
  armar el prompt, leer la caché o llamar al transporte.
- El endpoint es fijo: `http://127.0.0.1:11434`, modelo `llama3.2` y prompt
  `v1`. El dossier viaja como dato, no como instrucción.
- La caché guarda solo el texto resultante en
  `<data_dir>/cache/explanation/<clave>.txt`. La clave es sha256 de prefijo,
  huella del repo, dossier, modelo y versión del prompt, con longitudes
  big-endian y salida hex minúsculo de 64.
- En acierto de caché no se llama al transporte. Si falla la lectura o la
  validación de la caché, se devuelve `caché no disponible\n` y no se envía
  nada. Las entradas se validan contra symlinks, tamaño y UTF-8. Los
  directorios intermedios `cache` y `cache/explanation` se comprueban antes y
  después de `create_dir_all`; un junction o enlace se rechaza para no salir de
  `<data_dir>`. `read_explanation_file` consulta `fs::metadata` antes de
  `fs::read` y vuelve a comprobar lo leído; el límite sigue siendo 1.000.000
  bytes y el error fijo es `caché corrupta: explicación inválida`. El contrato
  `explanation_cache_rejects_junction_at_second_level` de `443da6a` cubre también
  `data/cache/explanation` para `load` y `save` sin sobrescribir el destino;
  `explanation_cache_contract` → 13/13.
- Este ADR **no sustituye** a `docs/adr/0006-web-local-radar.md`: aquel sigue
  gobernando la vista local del Radar, que no llama a IA.

## Alternativas rechazadas

- **APIs remotas**: rechazadas por `docs/adr/0002-ollama-local.md`; traen
  secretos, costo y dependencia de red. Aquí solo hay loopback fijo.
- **Guardar el dossier en claro**: rechazado. El dossier se redacta, se limita
  y no se persiste; la caché guarda la explicación, no el dossier, y la clave
  no ecoa su contenido.
- **IA escribiendo archivos**: rechazado. El modelo devuelve texto al proceso;
  quien escribe es `explanation_cache::save`, con clave validada y ruta fija.
  `src/strict.rs` existe como módulo de librería y todavía no está cableado a
  `explain_cached`, así que no se afirma que la respuesta ya pase por él.

## Consecuencias

- Positivo: el dossier no sale de la máquina sin permiso; repetir una
  explicación no reenvía el dossier; los errores son fijos y no filtran rutas.
- Negativo: hay una puerta de consentimiento más y una caché que validar.
- Hardening `fa41b6b`/`ce79efc`: los contratos Windows de junction y el test
  unitario de tamaño fijaron el RED; el GREEN añadió contención de directorios y
  lectura acotada. `443da6a` cerró la prueba de junction en segundo nivel con
  `explanation_cache_contract` → 13/13. La verificación final en `443da6a` quedó
  registrada en `docs/tdd-evidence.md`.
- Revisiones finales de `ce79efc` hechas: Rust con ADVERTENCIA, sin
  CRITICAL/HIGH; los 2 HIGH previos cerrados. Quedaban MEDIUM/LOW de TOCTOU
  residual por validar rutas en vez de handles y la prueba de junction en segundo
  nivel, cerrada esta última en `443da6a`. Seguridad con riesgo BAJO, sin
  hallazgos abiertos ni regresiones de consentimiento, envío tras fallo de caché,
  filtrado de errores ni llamadas remotas nuevas; 1 observación BAJA aceptada:
  ventana TOCTOU local, ya aceptada para la caché del Radar.
- Estado real: implementado en librería (S-007 a S-011), sin CLI ni botón web;
  sin push del hito 2 y sin cierre formal por herramientas NO EJECUTADAS
  (`cargo llvm-cov`, `cargo audit`, `gh` y Ollama real end-to-end). Ver
  `docs/tdd-evidence.md`.

## Nota histórica (2026-12-06)

El cliente Ollama descrito arriba fue reemplazado por FreeLLMAPI en
`docs/adr/0009-freeellmapi-local.md`. El consentimiento, la redacción, la
validación estricta y la caché por huella + modelo + prompt se conservan; los
nombres `llama3.2` y `v1` quedan como registro del estado anterior.
