# Especificación ejecutable de la ficha — lupa

Las decisiones generales están en `docs/decisiones.md`.

Este archivo convierte las frases de `docs/mvp.md` en assertions. Si algo no está acá,
quien implemente tiene que inventarlo y el test deja de probar un acuerdo.

## 1. Schema de la ficha

```rust
pub struct RadarCard {
    pub repo_id: String,        // ruta canónica del repo, normalizada con /
    pub fingerprint: String,    // sha256 hex, 64 caracteres en minúscula
    pub generated_at: String,   // RFC3339 UTC, p.ej. 2026-11-29T12:00:00Z
    pub from_cache: bool,       // true solo si se leyó de disco
    pub facts: RepoFacts,
}

pub struct RepoFacts {
    pub languages: Vec<Claim>,
    pub manifests: Vec<ManifestInfo>,
    pub license: Option<Claim>,
    pub entry_points: Vec<Claim>,
    pub start_commands: Vec<Claim>,
    pub git: GitFacts,
    pub tests_detected: Vec<Claim>,
    pub ci_detected: Vec<Claim>,
    pub risks: Vec<RiskFacts>,
    pub folder_map: Vec<FolderNode>,
    pub key_files: Vec<Claim>,
}

pub struct Claim { pub text: String, pub evidence: Vec<EvidenceRef> }
pub struct EvidenceRef { pub path: String, pub line: Option<u32> }
pub struct ManifestInfo { pub path: String, pub kind: String, pub line: u32 }
pub struct FolderNode { pub path: String, pub note: String }

pub enum RiskKind { Todo, LargeFile, MissingLockfile }
pub enum Severity { Info, Warn }
pub struct RiskFacts {
    pub kind: RiskKind,
    pub message: String,
    pub severity: Severity,
    pub evidence: Vec<EvidenceRef>,
}

pub struct GitFacts {
    pub branch: String,
    pub head: String,              // 7 caracteres
    pub head_full: String,
    pub last_commit_subject: String,
    pub commit_count: u32,
    pub dirty: bool,
}
```

### Obligatoriedad y orden de salida

- Obligatorios: `repo_id`, `fingerprint`, `generated_at`, `from_cache`, `facts.git`.
- Opcionales (pueden estar vacíos): `license`, `entry_points`, `start_commands`.
  Si están vacíos, el render escribe «no lo sé»; nunca inventa un valor.
- Orden fijo de render: lenguajes, licencia, entrada, arranque, git, tests, CI,
  riesgos, carpetas, archivos clave.
- Toda `Claim` debe tener al menos un `EvidenceRef`. Sin evidencia, se descarta.

## 2. Formato de cita

- `path` es relativo al repo, usando `/`, sin `./` ni `..`.
- `line` es 1-based. Se renderiza como `archivo:línea`; sin línea, `archivo`.
- Ejemplo: `README.md:6`, `src/main.rs:1`, `Cargo.toml:4`.
- Cita inválida (ruta fuera del repo, symlink que escapa, línea inexistente): descartar la `Claim`.
- Para directorios, `line = None` y se renderiza solo la ruta: `tests`, no `tests:1`.

## 3. Manifiesto a lenguaje

| Manifiesto | Lenguaje reportado | Precedencia |
|---|---|---|
| `Cargo.toml` | Rust | 10 |
| `package.json` | TypeScript si hay `tsconfig.json` o dependencia `typescript`; si no, JavaScript | 20 |
| `pyproject.toml`, `setup.py`, `requirements.txt` | Python | 30 |
| `go.mod` | Go | 40 |
| `pom.xml`, `build.gradle`, `build.gradle.kts` | Java o Kotlin según el archivo | 50 |
| `CMakeLists.txt`, `Makefile` | C/C++ solo si no hay otro manifiesto | 90 |
| `Dockerfile` | no cuenta como lenguaje; manifiesto auxiliar | — |

Regla: ordenar por precedencia ascendente y tomar hasta 3. Si hay dos manifiestos
con la misma precedencia, orden alfabético por ruta. La cita es `manifiesto:línea_del_nombre`.

## 4. Licencia

1. Si un manifiesto tiene campo `license` con valor SPDX, usar ese valor y citar su línea.
2. Si no, buscar en la raíz, sin distinguir mayúsculas: `LICENSE`, `LICENSE.txt`,
   `LICENSE.md`, `COPYING`, `COPYING.txt`.
3. En esos archivos, buscar en las primeras 5 líneas un SPDX conocido:
   MIT, Apache-2.0, BSD-3-Clause, GPL-3.0, MPL-2.0, ISC, Unlicense.
   La cita es la línea donde aparece; si aparece en la 1, `LICENSE:1`.
4. Si no hay evidencia: `license = None` y render «no lo sé».

## 5. Punto de entrada

Candidatos en este orden (se toman hasta 3, cada uno citado en `:1`):

- Rust: `src/main.rs`, `src/bin/*.rs`, `src/lib.rs`.
- JS/TS: `src/index.ts`, `src/index.js`, `index.ts`, `index.js`, campo `main` o `bin` de `package.json`.
- Python: `main.py`, `app.py`, `__main__.py`, `src/main.py`.
- Go: `cmd/*/main.go`, `main.go`.
- Java/Kotlin: `src/main/java/**/Main.java`, `src/main/kotlin/**/Main.kt`.

Si no hay ninguno: «no lo sé».

## 6. Comandos de arranque

1. Buscar bloques fences en el README y líneas que empiecen con `cargo run`,
   `npm run`, `python`, `go run`, `docker run`, `make`.
2. Tomar hasta 3 en orden de aparición, citando `README.md:<línea>`.
3. Si el README no aporta, usar el default del manifiesto: `cargo run` (Cargo.toml),
   `npm start` (package.json con script start), `go run .` (go.mod),
   `python main.py` (si existe main.py). Cita: `manifiesto:1`.
4. Si hay más de 3, truncar y agregar `+N más` como texto sin evidencia separada.

## 7. Tests, CI y riesgos

### Tests detectados

Rutas que cuentan: `tests/`, `*_test.rs`, `test_*.py`, `*.test.ts`, `*.spec.ts`,
`pytest.ini`, `jest.config.*`, `vitest.config.*`. Cita: `ruta` si es directorio (sin línea); `archivo:1` si es archivo. Ver apartado 2.

### CI detectada

Rutas que cuentan: `.github/workflows/*.yml`, `.github/workflows/*.yaml`,
`.gitlab-ci.yml`, `azure-pipelines.yml`, `Jenkinsfile`, `.circleci/config.yml`.
Cita: `ruta` si es directorio (sin línea); `archivo:1` si es archivo. Ver apartado 2.

### Riesgos

| Tipo | Regla | Severidad | Cita |
|---|---|---|---|
| Todo | `TODO`, `FIXME`, `HACK`, `XXX` en archivos de texto; máximo 3 por tipo | Info | `archivo:línea` |
| LargeFile | archivo de texto mayor a 500 KiB (configurable) | Warn | `archivo:1` |
| MissingLockfile | `Cargo.toml` sin `Cargo.lock`, `package.json` sin `package-lock.json`/`yarn.lock`/`pnpm-lock.yaml`, `go.mod` sin `go.sum` | Warn | `manifiesto:1` |

Tope total: 5 riesgos por ficha; si hay más, truncar por orden de aparición con `+N más`.

Exclusiones obligatorias al recorrer: `.git`, `target`, `node_modules`, `dist`,
`build`, `.venv`, `vendor`, `*.exe`, `*.dll`, `*.pdb`, `*.png`, `*.jpg`.
La presencia de lockfile NO es un riesgo; se reporta como información en `manifiestos`.

## 8. Contrato git

Siempre `Command`, nunca shell. Banderas comunes: `--no-pager`, `--no-color`,
`-c core.quotepath=false`. Forma: `git -C <repo> ...`.

| Hecho | Comando | Parseo |
|---|---|---|
| rama | `rev-parse --abbrev-ref HEAD` | salida tal cual |
| head completo | `rev-parse HEAD` | 40 hex |
| head corto | desde head completo | primeros 7 |
| último commit | `log -1 --format=%s` | una línea |
| cantidad de commits | `rev-list --count HEAD` | entero |
| dirty | `status --porcelain=v1 -z` | salida no vacía es `true` |
| lista de commits (hito 3) | `log -z --format=%H%x1f%h%x1f%an%x1f%aI%x1f%s` | separador `0x1f`, registros por `0x00` |

«Cantidad de commits» significa **historia alcanzable desde HEAD**, no `--all`.
Si no hay HEAD, `commit_count = 0` y error claro: «el repo no tiene commits».

Validación de refs: rechazar si empieza con `-`, si contiene caracteres fuera de
`[A-Za-z0-9_./^~-]`, o si no pasa `git check-ref-format`. Nunca interpolar en shell.

## 9. Huella y caché

```text
entradas = manifiestos + README + LICENSE + entry_points + archivos de CI  (los que existan)
para cada entrada ordenada por ruta:
    digest = ruta + 0x00 + sha256(contenido_del_archivo)
fingerprint = sha256(
    «lupa-radar-v1» + 0x00 +
    head_full + 0x00 +
    (dirty ? «1» : «0») + 0x00 +
    concatenar(digest)
)
```

- Se hashea **contenido**, no solo nombres. Un README modificado sin commit cambia la huella.
- `dirty` entra como booleano para detectar cambios que no tocan archivos clave.
- Resultado: 64 hex en minúscula. En modo web el fingerprint se recalcula en cada GET antes de servir; la caché en disco se usa solo si coincide.
- Clave de caché: `radar:<fingerprint>`.
- Ruta del archivo: `<data_dir>/cache/radar/<fingerprint>.json`.
- Formato: el mismo `RadarCard` serializado en JSON. Al guardar, `from_cache = false`;
  al leer, se fuerza `from_cache = true`.
- Antes de serializar se aplica `[privacy].redact` al texto de `Claim` y a `message` de
  `RiskFacts`. La caché se redacta igual que el dossier.
- Si la caché está corrupta: se ignora, se recalcula y se reporta código de salida 5 sin romper la ficha.

## 10. Panel y menú en el hito 1

Decisión: **render por líneas en terminal**, sin `ratatui` todavía. Es un panel interactivo
funcional, no un trabajo de diseño visual. `ratatui` se evalúa en el hito 3 con un ADR nuevo.

```text
RADAR — <repo>
...ficha...

[1] Explicar con IA   [2] Ver commits   [3] Comparar ramas   [q] Salir   [r] Redibujar
```

Comportamiento de las opciones (S-023, conectado tras los hitos 2 y 3):

- `apply_key` es pura: traduce `[1]`, `[2]` y `[3]` a `MenuAction` y nunca lanza IA ni toca el repo. `run_panel` ejecuta la acción con un `PanelActions` inyectado y vuelve a mostrar el menú; no sale.
- `[1]` → pregunta `¿Enviar el dossier redactado a FreeLLMAPI? ... [s/N]`. Solo `s` (sin distinguir mayúsculas) envía; cualquier otra respuesta escribe «explicación cancelada: no se envió nada». Con `s` se usa el mismo camino que `--explain --yes` (caché, validación estricta con el dossier).
- `[2]` → lista `hash corto + asunto`, igual que `lupa commits`.
- `[3]` → pide «Desde» y «Hasta [HEAD]»; sin «Desde» escribe «comparación cancelada: falta la ref de origen». Lista los archivos cambiados, igual que `lupa compare`.
- Los errores de git o de IA se muestran en el panel y se vuelve al menú.
- `[q]` o el fin de la entrada salen con código 0. `[r]` vuelve a dibujar el menú.

## 11. Contrato de CLI

```text
lupa [--repo <path>] [--serve [--port <0-65535>] [--data-dir <path>]]
```

Estado real en `src/main.rs`: se despachan `--serve`, `--explain` y los subcomandos `radar`, `doctor`, `commits`, `compare`, `diff`, `checks`, `review`, `export`, `history` y `tui`. Sin `--serve`, se abre el panel interactivo por líneas del apartado 10 o la TUI con `lupa tui`.

> Nota 2026-12-18: la web vigente es una SPA React + Vite embebida que consume la API JSON `/api/*` (ver `README.md` y ADR 0006). Los detalles multipágina de este apartado son el contrato histórico que precedió a la SPA.

- `--repo`: por defecto `.`. Debe ser un repo git válido; se valida antes de abrir el puerto.
- `--serve`: sirve la ficha del Radar por HTTP solo en `127.0.0.1`; sin IA.
- `--port`: por defecto `7878` (`DEFAULT_PORT` en `src/interfaces/web/config.rs`); `0` deja que el sistema elija y se imprime `listening on 127.0.0.1:<puerto>` en stdout con `writeln!` y `flush`.
- `--data-dir`: `LUPA_DATA_DIR`, o `LOCALAPPDATA/lupa` en Windows, o `XDG_DATA_HOME/lupa`, o `HOME/.local/share/lupa`. Si no hay ninguno o queda dentro del repo, error de configuración (código `4`) antes de crear nada.
- Cualquier argumento no reconocido: error de configuración con código `4` y una línea en stderr (`src/interfaces/cli.rs`). El parseo usa `env::args_os()` y `parse_args_from`; un argumento no UTF-8 devuelve el mensaje fijo `argumento no válido` (código `4`) en vez de panic.

### Contrato HTTP del modo `--serve`

| Caso | Estado | Cuerpo o cabecera |
|---|---|---|
| `GET /` con Host local | 200 | HTML de la ficha con `<h1>Radar`, citas `archivo:línea`, `data-cache="miss\|hit"` y `data-fingerprint` de 64 hex |
| Host distinto de `localhost` o `127.0.0.1` con el puerto enlazado real | 403 | `forbidden\n`; sin HTML del Radar |
| otro método | 405 | `method not allowed\n` y cabecera `Allow: GET` |
| otra ruta | 404 | `not found\n`; no se lee ni se devuelve contenido del repo |
| petición > 8192 bytes | 431 | `request too large\n`; se drena con 100 ms por lectura y presupuesto total de 200 ms para no bloquear el siguiente GET |
| petición malformada, incluida línea con solo LF | 400 | `bad request\n` |
| fallo al construir la ficha | 500 | mensaje fijo según `LupaError`, sin datos del repo |

- `Connection: close`, `Cache-Control: no-store` y `Content-Length` exacto.
- Toda respuesta, incluidas las de error, lleva `X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY` y `Content-Security-Policy: default-src 'none'; style-src 'unsafe-inline'; base-uri 'none'; frame-ancestors 'none'`.
- Todo texto y toda cita del repo pasan por `escape_html` antes de interpolarse. Sin `<script>`, `@import`, `fetch(`, `http://` ni `https://`: la página no hace red.
- Cada GET revalida la ficha con `cache::load_or_build`; no hay ficha en memoria entre peticiones. Un cambio del repo se ve en el siguiente GET; sin cambios, la segunda visita sirve la caché en disco y marca `data-cache="hit"`.
- `parse_request` exige CRLF en la línea de petición; el Host se lee solo antes de `\r\n\r\n`. La lectura total de la petición tiene plazo de 500 ms y cada lectura de 100 ms. `serve` propaga el error de `accept` y los fallos de I/O de `shutdown` y `drain`; un fallo al atender escribe `error al atender la conexión` en stderr, sin rutas ni datos del repo.
- En la vista web, una licencia vacía no imprime «no lo sé» (`tests/web_contract.rs`).
- El contrato completo está en `stories/S-021-serve-radar-web.md` y se comprueba en `tests/web_contract.rs`. La última verificación general fue `cargo test --all-targets` → exit 0, 26 passed, 0 failed.
- La prueba manual real con `--port 0` registró STATUS1=200, HAS_RADAR=True, HAS_CITATION=True, CACHE1_MISS=True, CACHE2_HIT=True, FINGERPRINT_CHANGED=True, CSP=default-src 'none'; style-src 'unsafe-inline'; base-uri 'none'; frame-ancestors 'none', NOSNIFF=nosniff, FRAME=DENY, BAD_HOST_403=True, NO_RADAR_IN_403=True, GOOD_HOST_200=True y PROC_STOPPED=True.

| Código | Significado |
|---|---|
| 0 | correcto |
| 1 | error inesperado |
| 2 | repo inválido |
| 3 | git no disponible |
| 4 | configuración inválida |
| 5 | caché corrupta o no writable (degradación, no fatal) |

El código `4` también cubre un `--data-dir` que falte o que quede dentro del repo, y un argumento no reconocido. En modo `--serve`, los errores previos al arranque salen por stderr y los fallos de petición se responden con los estados HTTP fijos de la tabla anterior; el cuerpo no repite rutas ni datos del repo.

Errores: una sola línea en stderr, sin stack traces y sin exponer secretos.
Los mensajes de «no disponible» no son error: salen por stdout con código 0.

## 12. Dependencias previstas

Hito 1: `clap` (CLI), `serde` + `serde_json` (ficha y caché), `toml` (config),
`thiserror` (errores), `sha2` (huella), `time` (timestamp), `regex` (redacción).
Sin dependencias nativas, sin `unsafe` y sin FFI.
Diferidas: `ratatui` (hito 3), cliente HTTP (hito 2).

## 13. Seguridad adicional

- El `endpoint` debe ser el fijo de FreeLLMAPI (`http://127.0.0.1:31415`);
  cualquier otro valor es error de configuración (código 4) y se rechaza antes de
  conectar. Sin `LUPA_FREELLMAPI_KEY`, en un fallo de caché, la explicación falla con un mensaje fijo; un acierto de caché no lee la clave.
- El dossier sale de la máquina hacia proveedores gratuitos de terceros; la
  redacción y el consentimiento son obligatorios.
- Recorrido con profundidad máxima de 2 niveles para el mapa y 40 archivos como tope.
- `symlink_metadata`: todo symlink que resuelva fuera del repo se descarta.
- Ninguna ruta del repo se escribe jamás.

## 14. Métrica de experiencia

«Menos de 10 segundos» se mide con:

```powershell
Measure-Command { lupa --repo <ruta-de-un-repo-demo> radar }
```

Es un objetivo de experiencia, **no** un assertion automatizado. No entra en los tests.