# lupa

**Copiloto local de revisión de código.** Radar para entender un repositorio desconocido, Lupa para revisar un cambio concreto: commits, diferencias, chequeos deterministas y explicación con citas verificables.

[![CI](https://github.com/Jjonathanpp/lupa/actions/workflows/ci.yml/badge.svg)](https://github.com/Jjonathanpp/lupa/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/Rust-2021-000?logo=rust&logoColor=white)
![React](https://img.shields.io/badge/React-18-61DAFB?logo=react&logoColor=black)
![Vite](https://img.shields.io/badge/Vite-8-646CFF?logo=vite&logoColor=white)
![License](https://img.shields.io/badge/license-MIT-green)

## Qué hace

| Vista | Qué te da |
|---|---|
| **Radar** | Ficha determinista del repo: lenguajes, manifiestos, licencia, puntos de entrada, comandos de arranque, hechos de Git, tests, CI, riesgos, mapa de carpetas y archivos clave, siempre con citas `archivo:línea`. |
| **Lupa** | Lista de commits, comparación entre refs, diff unificado, chequeos de secretos/TODO/archivos grandes/lockfile, revisión opcional con IA y exportación de un resumen PR en Markdown. |
| **Web local** | SPA React + Vite servida por el propio binario en `127.0.0.1`: Radar, historial del ledger, resumen PR y explicación con vista previa, token anti-falsificación y consentimiento explícito. |
| **TUI** | Interfaz de terminal con ratatui para recorrer el Radar, commits, compare, diff, checks, explicación, review, export, historial, ayuda y ajustes. |
| **CLI** | Los mismos flujos automatizables desde los subcomandos `radar`, `doctor`, `commits`, `compare`, `diff`, `checks`, `review`, `export`, `history` y `tui`. |

La IA es **opcional** y solo se llama a través de **FreeLLMAPI** en loopback (`127.0.0.1:31415`). lupa no escribe en el repositorio analizado, no hace commit, no hace push y no ejecuta auto-fix.

## Cómo está hecha

Backend Rust organizado por capas, con dependencias apuntando hacia dentro:

```text
src/
├── domain/           # Modelos puros y errores de dominio (card, claim, commit, diff, risk, mod, git_facts)
├── application/      # Casos de uso: radar, cache, checks, doctor, dossier, explain_cli,
│                     # explanation, export, review, strict, summary
├── infrastructure/   # Adaptadores: git, facts/*, evidence, fingerprint, redaction,
│                     # cache_guard, explanation_cache, ledger, llm, repo
├── interfaces/       # Entradas: cli, panel (líneas), tui (ratatui), web (SPA + API JSON)
├── lib.rs            # Declara las capas y mantiene re-exports de compatibilidad
└── main.rs           # Punto de entrada del binario
```

Frontend por features, sin router externo y con fuentes locales:

```text
frontend/src/
├── app/              # App, router por History API y navegación
├── shared/           # Cliente API, tipos, componentes reutilizables y estilos
├── features/
│   ├── radar/        # Radar y sus componentes de citas, riesgos, carpetas y claims
│   ├── history/      # Historial local
│   ├── summary/      # Resumen PR
│   └── explain/      # Explicación con consentimiento y vista previa
└── test/             # Vitest + Testing Library
```

El build de la SPA se emite en `src/interfaces/web/static/` y `build.rs` lo embebe en el binario. El servidor solo escucha en `127.0.0.1`, valida Host y sirve la SPA con CSP estricta y la API JSON bajo `/api/*`.

### API local

| Método | Ruta | Uso |
|---|---|---|
| `GET` | `/api/health` | Estado del servidor local. |
| `GET` | `/api/radar` | Ficha Radar redactada, con huella y caché. |
| `GET` | `/api/history` | Entradas del ledger, más recientes primero y redactadas. |
| `GET` | `/api/explain` | Vista previa del dossier redactado, huella y token. |
| `POST` | `/api/explain` | Explicación IA tras consentimiento explícito; exige token y huella vigentes (409 si el repo cambió). |
| `POST` | `/api/summary` | Resumen PR Markdown determinista para dos refs; registra `export`. |

Cualquier otra ruta de la SPA devuelve `index.html` (client-side routing); los recursos ausentes y las rutas `/api/*` desconocidas devuelven 404.

## Qué hay en el repo

```text
.
├── .github/workflows/ci.yml   # CI: backend Rust en windows-latest y frontend en ubuntu-latest
├── Cargo.toml / Cargo.lock    # Dependencias Rust fijadas
├── build.rs                   # Embebe src/interfaces/web/static en el binario
├── src/                       # Backend por capas (ver arriba)
├── frontend/                  # SPA React + TypeScript + Vite + tests Vitest
├── tests/                     # Contratos de integración/CLI/API y soporte de fixtures
├── docs/                      # ADRs, backlog, memoria, threat model y evidencia TDD
├── README.md
└── VERIFICATION_REPORT.md
```

## Requisitos

- **Rust stable** (edición 2021; verificado con 1.96.0) y Cargo.
- **Git** disponible en `PATH` (lupa resuelve el binario a ruta absoluta).
- **Node.js 24 + npm** solo si vas a desarrollar o reconstruir el frontend; el binario compilado ya incluye la SPA.

## Levantar el proyecto

```bash
git clone https://github.com/Jjonathanpp/lupa.git
cd lupa
cargo build --release
cargo run -- --repo <ruta-al-repo> --serve --port 7878
```

Abre `http://127.0.0.1:7878`. Usa `--port 0` para que el sistema elija un puerto libre (se imprime el puerto real) y `--data-dir <ruta-fuera-del-repo>` para elegir dónde viven caché, explicaciones y ledger. Si no se indica `--data-dir`, se usa `LUPA_DATA_DIR` y luego el directorio de datos de la plataforma.

### Desarrollo del frontend

```bash
cd frontend
npm ci
npm run dev
```

En desarrollo, Vite sirve la SPA en `http://localhost:5173` y proxya `/api` a `LUPA_WEB_URL` (por defecto `http://127.0.0.1:7878`). Para actualizar la SPA embebida en el binario:

```bash
cd frontend
npm run build
```

Esto escribe en `src/interfaces/web/static/`; luego recompila con `cargo build`.

### Otras interfaces

```bash
# Panel interactivo por líneas
cargo run -- --repo <ruta-al-repo>

# TUI con ratatui
cargo run -- tui --repo <ruta-al-repo> [--data-dir <ruta>]

# Explicación IA con consentimiento explícito
cargo run -- --repo <ruta-al-repo> --explain --yes [--data-dir <ruta>]
```

Sin `--yes`, `--explain` imprime `consentimiento requerido` y no envía nada. En la web, el envío exige marcar la casilla de consentimiento y el token de la vista previa; si el repo cambió entre la vista previa y el envío, la API responde 409 sin leer caché ni llamar al modelo.

## Demo

```bash
# Inspeccionar commits recientes
lupa commits --repo <ruta-al-repo>

# Comparar dos referencias
lupa compare --repo <ruta-al-repo> --from <ref-base> --to <ref-head>

# Ver el diff unificado
lupa diff --repo <ruta-al-repo> --from <ref-base> --to <ref-head>

# Chequeos deterministas sobre el diff (secretos, TODO, archivos grandes, lockfile)
lupa checks --repo <ruta-al-repo> --from <ref-base> --to <ref-head>

# Revisión determinista + IA opcional (sin --yes solo imprime los hallazgos deterministas)
lupa review --repo <ruta-al-repo> --from <ref-base> --to <ref-head>

# Resumen PR en Markdown y registro en el ledger
lupa export --repo <ruta-al-repo> --from <ref-base> --to <ref-head> --data-dir <ruta-datos>

# Historial local, más reciente primero
lupa history --repo <ruta-al-repo> --data-dir <ruta-datos>
```

La evidencia real de RED/GREEN por historia está en [`docs/tdd-evidence.md`](docs/tdd-evidence.md).

## Seguridad y privacidad

- **Solo loopback:** el servidor web escucha en `127.0.0.1` y rechaza un `Host` que no sea `localhost` o `127.0.0.1`.
- **Redacción obligatoria:** todo texto que se publica o se envía a la IA pasa por redacción de secretos; las citas y rutas se validan antes de mostrarse.
- **Citas estrictas:** cada línea de la explicación debe respaldarse con una cita verificable del dossier; si no, se convierte en `no lo sé`.
- **Consentimiento explícito:** la IA solo se llama con `--yes`, confirmación en la TUI o casilla + token en la web. El dossier se envía a proveedores gratuitos de terceros a través de FreeLLMAPI aunque el transporte sea local; el consentimiento cubre ese envío.
- **API key fuera del repo:** `LUPA_FREELLMAPI_KEY` se lee del entorno y nunca se guarda ni se imprime. `.env` está en `.gitignore`.
- **Caché y ledger fuera del repo:** `--data-dir` no puede apuntar dentro del repositorio analizado. La caché del Radar y de explicaciones rechaza enlaces/junctions y escribe de forma atómica.
- **La IA no toca el repo:** no escribe archivos, no hace commit, no hace push y no ejecuta auto-fix.

Más detalle en [`docs/threat-model.md`](docs/threat-model.md) y los ADR de [`docs/adr/`](docs/adr/).

## Tests y calidad

Backend:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo llvm-cov --all-targets --summary-only --fail-under-lines 80
cargo audit
```

Frontend:

```bash
cd frontend
npm run lint
npm run typecheck
npm run test
npm run build
npm audit --audit-level=high
```

## CI/CD

El workflow [`.github/workflows/ci.yml`](.github/workflows/ci.yml) se ejecuta en cada **pull request** hacia `main` y en cada **push** a `main`:

- **Backend (Rust)** en `windows-latest`: `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --all-targets`, cobertura con `cargo llvm-cov` (umbral 80 % de líneas) y `cargo audit`.
- **Frontend (React/Vite)** en `ubuntu-latest`: `npm ci`, `npm run lint`, `npm run typecheck`, `npm run test`, `npm run build` y `npm audit --audit-level=high`.

Flujo de trabajo: rama corta → PR a `main` → checks en verde → merge. No se hace push directo a `main`.

## Problemas comunes

| Síntoma | Causa probable | Solución |
|---|---|---|
| `dirección en uso` al arrancar `--serve` | Puerto 7878 ocupado. | Usa `--port 0` o indica otro puerto. |
| `servidor de IA local no disponible` | FreeLLMAPI no está escuchando en `127.0.0.1:31415` o la respuesta no es válida. | Arranca FreeLLMAPI local; un acierto de caché no necesita el servidor. |
| `falta la API key de FreeLLMAPI (LUPA_FREELLMAPI_KEY)` | Se pidió IA sin clave en el entorno. | Exporta `LUPA_FREELLMAPI_KEY` en la sesión; no la escribas en el repo. |
| `el directorio de datos no puede estar dentro del repo` | `--data-dir` apunta al repo analizado. | Usa una ruta fuera del repo o deja que lupa use `LUPA_DATA_DIR`/el directorio de plataforma. |
| La web muestra una versión vieja del frontend | La SPA embebida no se reconstruyó. | `cd frontend && npm run build` y recompila el binario Rust. |
| `configuración inválida: argumento no reconocido` | El subcomando o la bandera no existe para esa orden. | Consulta `lupa help` o `lupa help <subcomando>`. |

## Documentación

- [`docs/tdd-evidence.md`](docs/tdd-evidence.md) — registro RED/GREEN y verificación por historia.
- [`docs/backlog.md`](docs/backlog.md) — épicas, historias y estado.
- [`docs/adr/`](docs/adr/) — decisiones de arquitectura.
- [`frontend/README.md`](frontend/README.md) — convenciones y scripts del frontend.
- [`VERIFICATION_REPORT.md`](VERIFICATION_REPORT.md) — última verificación local ejecutada.

## Licencia

MIT.
