# Decisiones cerradas — lupa

Fecha: 2026-11-29. Acá quedan **todas** las incógnitas resueltas antes de empezar.
Es la fuente única. Si algo no está acá ni en `docs/ficha-spec.md`, no se decide
improvisando durante la implementación: se vuelve a preguntar.

## Entorno y reglas generales

| # | Incógnita | Respuesta |
|---|---|---|
| D-01 | ¿Cuánto tiempo hay? | 2-3 meses, 6-8 h/semana. El hito 1 se reserva 1-2 semanas. |
| D-02 | ¿Hardware especial? | No. Windows, máquina normal, sin GPU ni servicios externos. |
| D-03 | ¿Edición de Rust? | Edición 2021, toolchain `stable` actual. No se fija MSRV. |
| D-04 | ¿Versiones de crates? | Las que resuelva `Cargo.lock`. No se fijan a mano. |
| D-05 | ¿Se permite `unsafe` o FFI? | No. Prohibidos en todo el MVP. |
| D-06 | ¿Solo `std`? | No: `std` más los crates puros de `ficha-spec.md` §12. Cero dependencias nativas. |
| D-07 | ¿Demo pública? | No. El repo demo es local. Publicar solo si el usuario lo pide. |
| D-08 | ¿Idioma? | Español en documentación y respuestas. Comandos en PowerShell. |

## Arranque y configuración

| # | Incógnita | Respuesta |
|---|---|---|
| D-09 | ¿Bootstrap? | `cargo init --bin --name lupa` dentro del directorio existente; nunca `cargo new`. |
| D-10 | ¿Dónde está la config? | `<data_dir>/lupa.toml`, con `data_dir = C:\Users\jonat\AppData\Roaming\lupa`. |
| D-11 | ¿Se lee config en el hito 1? | No. Hoy se usan defaults embebidos y el ejecutable solo acepta `--repo`; no se abre `<data_dir>/lupa.toml`. El cargador mínimo queda para el hito 2. |
| D-12 | ¿Config inválida? | Diseño para cuando exista el cargador (hito 2): una línea en stderr y código 4, sin stack trace. Hoy no se lee config, así que no hay config que validar. |
| D-13 | ¿Cómo se sabe que un repo es «conocido»? | Por la existencia de un JSON de caché válido bajo su huella. **No hay `RepoRegistry` separado** en el hito 1. |
| D-14 | ¿Directorio de datos no escribible? | Hoy se propaga el error de I/O y el proceso termina con código 1; no hay degradación sin caché. La degradación con código 5 queda para un hito posterior. Nunca se escribe dentro del repo analizado. |

## Ficha y extracción

| # | Incógnita | Respuesta |
|---|---|---|
| D-15 | ¿Codificación de archivos? | UTF-8. Si una cita no se puede leer como UTF-8, el error se propaga y sale con código 1 (D-46); no se omite en silencio. Los lockfiles y archivos auxiliares se detectan por existencia (`is_file`) y no requieren UTF-8; los manifiestos (`Cargo.toml`, `package.json`, …) sí se leen como UTF-8 y propagan el error. |
| D-16 | ¿Saltos de línea? | Se normalizan CRLF a `\n` antes de contar líneas. Las citas siguen siendo 1-based. |
| D-17 | ¿Citas de directorios? | Sin línea: `tests`, no `tests:1`. Las citas de archivo sí llevan `:línea`. |
| D-18 | ¿Cuántos riesgos? | Máximo 5 en total y hasta 3 del mismo tipo; se trunca por orden de aparición con `+N más`. |
| D-19 | ¿Qué lockfile cuenta para JS? | `package-lock.json`, `yarn.lock` o `pnpm-lock.yaml`: cualquiera sirve. |
| D-20 | ¿Dockerfile? | Manifiesto auxiliar: se detecta y se lista, pero **no** se reporta como lenguaje. |
| D-21 | ¿Ruta del repo? | Absoluta, con `/`, sin barra final. Relativa a `%CD%` si se pasa relativa. |
| D-22 | ¿Límites? | 40 archivos como tope, profundidad 2 para el mapa, hasta 3 lenguajes/entradas/comandos. |
| D-23 | ¿Redacción? | `redact()` central sobre todo texto publicable (claims, riesgos, rama, subject y notas), antes de mostrar y antes de guardar en caché. Las citas y rutas se validan y se descartan si no son verificables. Requiere crate `regex`. |

## CLI y panel

| # | Incógnita | Respuesta |
|---|---|---|
| D-24 | ¿Modos? | Diseño de la CLI: `radar` imprime y sale; sin subcomando abre el panel; `commits`, `diff` y `review` dicen «no disponible» con código 0; `doctor` solo verifica `git`. Estado real del hito 1: `main.rs` solo acepta `--repo` y abre el panel; `build_card` y `load_or_build` viven en la librería y se ejercen desde tests. El despacho de subcomandos queda para el hito 2. |
| D-25 | ¿Flag desconocido? | Diseño para el hito 2: código 4 con una línea de error. Hoy se ignora; `--repo` sin valor usa `.`. |
| D-26 | ¿Teclas del panel? | Solo `[1]`, `[2]`, `[3]`, `[q]` y `[r]`. Cualquier otra tecla se ignora. Sin flechas en el hito 1. |
| D-27 | ¿Opciones [1][2][3]? | Mensaje de «disponible en el hito 2/3» por stdout, código 0. No lanzan IA ni tocan el repo. |
| D-28 | ¿Render? | Por líneas, sin `ratatui`. Se evalúa `ratatui` en el hito 3 solo si el render por líneas no permite navegar archivos/diffs; decisión con ADR nuevo. |

## IA (impacta los hitos 2 y 3, cerrado igual)

| # | Incógnita | Respuesta |
|---|---|---|
| D-29 | ¿Modelo? | `auto` de FreeLLMAPI, que elige y hace fallback entre modelos gratuitos, con plazo total de 120 s para conectar, escribir y leer; el timeout de lectura se recalcula con el tiempo restante en cada vuelta, no se reinicia por cada byte. Si falta el servidor o expira, se muestra un error fijo y el Radar se conserva. Sin fallback propio a otras APIs. |
| D-30 | ¿Endpoint? | Solo `http://127.0.0.1:31415`. Cualquier otra IP, dominio o puerto se rechaza antes de abrir conexión. Cliente HTTP manual por TCP, sin dependencias nuevas. La clave se lee de `LUPA_FREELLMAPI_KEY` y nunca se guarda en el repo. |
| D-31 | ¿Versión del prompt? | Constante `"v2"`, incluida en la clave de caché de explicación. |
| D-32 | ¿Consentimiento? | Obligatorio en el hito 2 antes de enviar el dossier; sin consentimiento no se envía nada. |
| D-33 | ¿Dossier? | Máximo 12.000 caracteres, redactado, tratado como dato y nunca como instrucción. |
| D-34 | ¿Afirmación sin cita? | Se convierte en «no lo sé» mediante `StrictValidator`. |
| D-35 | ¿`gh` CLI? | No se integra. S-018 exporta Markdown local. Los PRs reales quedan fuera del proyecto. |

## Persistencia y verificación

| # | Incógnita | Respuesta |
|---|---|---|
| D-36 | ¿Ledger append-only? | Aceptado para el **hito 6**, sin impacto en el hito 1. JSONL con hash por entrada. |
| D-37 | ¿Compactación del ledger? | Al superar 10.000 entradas o 10 MiB, conservar las últimas 1.000. |
| D-38 | ¿Theming del hito 6? | Solo colores ANSI en terminal. No hay fase de diseño visual. |
| D-39 | ¿Cobertura si falta `cargo llvm-cov`? | Se reporta como NO MEDIDA y el hito no se marca cerrado. No se inventa el porcentaje. |
| D-40 | ¿`cargo audit` si no está? | Igual: NO EJECUTADO, hito no cerrado. |
| D-41 | ¿Métrica de 10 segundos? | Se mide con `Measure-Command`, pero no es assertion automatizado. |
| D-42 | ¿Evidencia TDD? | RED y GREEN reales en `docs/tdd-evidence.md`. Si no se ejecutó, se escribe «No ejecutado». |
| D-43 | ¿Dónde vive la caché de Radar? | `<data_dir>/cache/radar/<fingerprint>.json`, con índice por repo en `<data_dir>/cache/radar/latest/<hash-del-repo>.json`. |
| D-44 | ¿Cuándo se invalida la caché? | Si cambian HEAD, `dirty` o el contenido que entra en la huella. Una ficha corrupta se recalcula y no hace fallar el comando. |
| D-45 | ¿Se guarda contenido sin redactar? | No. `RadarCard::redacted()` se aplica al construir, al guardar y al leer; sanea también todas las evidencias y rutas. La caché comprueba repo, GitFacts completos, huella recalculada y redacción antes de reutilizar la ficha. `from_cache` solo es `true` si la ficha se leyó de disco; al reconstruir se fuerza `false` y el índice usa los GitFacts leídos de git. |
| D-46 | ¿Qué pasa si falla una lectura durante extracción o huella? | Se propaga el error; no se produce una ficha parcial. Una ruta citada que no existe se descarta; una que existe pero no se puede leer hace fallar. Los mensajes son fijos y no repiten la ruta. |
| D-47 | ¿Escrituras de caché concurrentes o TOCTOU? | Limitación aceptada para uso local monoproceso: no hay lock ni rename atómico en el hito 1. Las fichas se validan cruzadamente (repo, git, huella y redacción) antes de servirse. |
| D-48 | ¿Dónde vive la identidad del repo? | En `src/repo.rs`. `radar` y `cache` usan la misma función `repo_id`; no hay `normalize` duplicado. |
| D-49 | ¿Dónde vive la caché de explicación? | `<data_dir>/cache/explanation/<clave>.txt`, fuera del repo. La clave es hex minúsculo de 64 y no contiene rutas. `load`/`save` validan la clave, rechazan symlinks y archivos no regulares, limitan 1.000.000 bytes y exigen UTF-8; los errores son fijos y no repiten rutas. |
| D-50 | ¿Qué pasa si falla la caché de explicación? | Falla cerrado con `caché no disponible\n` (`ExplanationError::CacheUnavailable`). Un fallo de lectura o validación nunca se convierte en envío al modelo; un fallo de guardado tras una respuesta ya obtenida devuelve el mismo mensaje fijo y no genera reintento. En acierto de caché no se llama al transporte. |
| D-51 | ¿Cómo se deriva la clave de caché de explicación? | SHA-256 del prefijo `lupa-explanation-v1` más huella del repo, dossier, modelo (`auto`) y versión del prompt (`v2`); cada campo lleva su longitud en big-endian para separar límites; salida hex minúsculo de 64. |
| D-52 | ¿Cómo se contiene la caché de explicación? | `ensure_plain_directory` y `ensure_cache_directories` validan `cache` y `cache/explanation` antes y después de `create_dir_all`; rechazan symlinks y junctions en esos niveles para que lectura y escritura no salgan de `<data_dir>`. `read_explanation_file` mide con `fs::metadata` antes de `fs::read` y vuelve a comprobar el tamaño leído; el límite sigue siendo 1.000.000 bytes y el error fijo para una entrada inválida es `caché corrupta: explicación inválida`. `443da6a` añadió `explanation_cache_rejects_junction_at_second_level` para `data/cache/explanation`: `load` y `save` rechazan el junction y no sobrescriben el destino; `explanation_cache_contract` → 13/13. La validación mira rutas, no handles: queda una ventana TOCTOU local como deuda aceptada, igual que en la caché del Radar. |
| D-53 | ¿FreeLLMAPI y privacidad? | FreeLLMAPI corre en `127.0.0.1:31415` y enruta el dossier a proveedores gratuitos de terceros; el contenido seleccionado del repo sale de esta máquina. Se mantienen la redacción y el consentimiento. FreeLLMAPI solo funciona con la app abierta en esta PC, la latencia y disponibilidad de los modelos gratis varían y el cupo es compartido con OpenCode; no es un servicio de producción. |
| D-54 | ¿Falta la API key? | Sin `LUPA_FREELLMAPI_KEY` (ausente, vacía, en blanco o con bytes fuera del rango gráfico ASCII imprimible), cuando hay que enviar, no se abre conexión; el error fijo es `falta la API key de FreeLLMAPI (LUPA_FREELLMAPI_KEY)\n`. Un acierto de caché no lee la clave. La clave nunca entra en código, docs, git, logs, errores ni en la clave de caché. |
