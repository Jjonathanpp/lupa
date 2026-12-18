# ADR 0006 — Radar como web local en 127.0.0.1

Fecha: 2026-11-30.

## Contexto

El hito 1 tenía una ficha Radar determinista y un panel por líneas, sin IA
(`docs/adr/0005-backend-only-sin-frontend.md`). El usuario pidió ver esa ficha
en el navegador local, sin frameworks, y fijó el diseño visual de la vista.

## Decisión

Servir la ficha con el propio binario `lupa`:

```text
lupa --repo <ruta> --serve [--port <0-65535>] [--data-dir <ruta>]
```

- Bind solo en `127.0.0.1`, sin red remota ni archivos estáticos.
- Solo se acepta Host `localhost` o `127.0.0.1` (con o sin el puerto enlazado real); con `--port 0` se compara contra el puerto elegido por el sistema, no contra `0`. Otro Host responde 403 con `forbidden\n` y sin HTML del Radar.
- Toda respuesta lleva `X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY` y `Content-Security-Policy: default-src 'none'; style-src 'unsafe-inline'; base-uri 'none'; frame-ancestors 'none'`.
- `GET /` devuelve HTML con `<h1>Radar`, citas `archivo:línea` y las marcas
  `data-cache="miss|hit"` y `data-fingerprint` de 64 hex. Cada GET revalida git,
  huella y redacción; no hay ficha en memoria entre peticiones.
- `parse_request` exige CRLF; una línea con solo LF responde 400. El Host se lee solo antes de `\r\n\r\n`. La lectura total de la petición tiene un plazo de 500 ms, con 100 ms por lectura; las peticiones grandes se drenan con 200 ms de presupuesto y siguen respondiendo 431.
- El HTML no incluye `<script>`, `@import`, `fetch(`, `http://` ni `https://`.
- El directorio de datos queda fuera del repo; si no, error de configuración (código 4).
- La ficha es la del Radar determinista: esta vista no llama a IA.
- Contrato completo: `stories/S-021-serve-radar-web.md`; tests: `tests/web_contract.rs`. Última verificación general: `cargo test --all-targets` → 26 passed, 0 failed.

## Alternativas

- Seguir solo con el panel por líneas: descartada para esta vista porque el usuario
  pidió navegador. El panel sigue existiendo y no se quitó.
- App nativa: no elegida; no hay implementación ni decisión registrada en los
  archivos revisados (no lo sé).
- Web remota: descartada; el bind es solo loopback y la página no contiene URLs remotas.

## Consecuencias

- Positivo: el Radar se puede ver en el navegador sin instalar frameworks; el
  contrato de la historia excluye dependencias nuevas.
- Negativo: aparece la capa `src/web/` (`cli`, `config`, `escape`, `html`,
  `http`, `server`, `status`), con parseo de peticiones, límites, drenaje y
  errores fijos que hay que mantener.
- Sin IA: `--serve` sirve la ficha ya construida; no envía nada a un modelo.
- Sin red remota: solo `127.0.0.1`; sin subcomandos HTTP.
- Caché fuera del repo: servir no escribe dentro del repo (test con snapshot).
- `serve` propaga el error de `accept` y los fallos de I/O de `shutdown` y `drain`; un fallo al atender una conexión escribe `error al atender la conexión` en stderr, sin rutas ni detalles del repo.
- El parseo de CLI usa `env::args_os()` y `parse_args_from`; un argumento no UTF-8 devuelve `argumento no válido` (código 4) en vez de panic.

## Estado

Aceptado e implementado. Primer par RED `a5d3baa` / GREEN-refactor `ebb9e75` (20 tests en `web_contract`) y cierre final con RED `ef00fb7`, `3447dfb`, `3a059cb`, `dee4fa2`, `7825cce`, `9e65a46`, `4d9e607` y GREEN/refactor `89d4369`, `3d77e13`, `96534c8`, `fbae692`, `3496ec2`, `e30ae7f`, `54f29b7`, `1bf1ae8`. Verificación final: `cargo test --all-targets` → exit 0, 26 passed, 0 failed; `cargo fmt --all -- --check` y `cargo clippy --all-targets -- -D warnings` → exit 0. Prueba manual real con `--port 0`: STATUS1=200, HAS_RADAR=True, HAS_CITATION=True, CACHE1_MISS=True, CACHE2_HIT=True, FINGERPRINT_CHANGED=True, CSP=default-src 'none'; style-src 'unsafe-inline'; base-uri 'none'; frame-ancestors 'none', NOSNIFF=nosniff, FRAME=DENY, BAD_HOST_403=True, NO_RADAR_IN_403=True, GOOD_HOST_200=True y PROC_STOPPED=True. Cobertura (`cargo llvm-cov`), auditoría (`cargo audit`) y PR (`gh`) siguen NO EJECUTADOS; ver `docs/tdd-evidence.md`.

- Alcance de esta evidencia: estado tras `1bf1ae8`. Las verificaciones y la prueba manual son las aportadas para este cierre; no se ejecutaron `cargo llvm-cov`, `cargo audit` ni `gh`.

## Nota 2026-12-09 — renovación visual (S-026)

Se mantiene la paleta y la tipografía fijadas por el usuario. Se agregan solo
dos tonos de apoyo para estados (`--warn:#F59E0B`, `--info:#38BDF8`) y un fondo
secundario (`--card2:#111830`). La página sigue sin scripts, sin `@import` y sin
URLs remotas; los riesgos largos se pliegan con `<details>` (sin JS). Contrato
en `tests/web_view_contract.rs`.

## Nota 2026-12-15 — web multipágina sin JS y CLI de ledger/export (histórico; superada el 2026-12-18)

Se amplió la web local sin salir del contrato loopback y sin JavaScript (las rutas `src/web/*.rs` citadas aquí son históricas; ver la nota 2026-12-18):

- Rutas: `GET /` (Radar), `GET /historial`, `GET /resumen?from=<ref>&to=<ref>`, `GET /explicar` (vista previa) y `POST /explicar` (envío con consentimiento). El despacho vive en `src/web/app.rs`; las páginas comparten `src/web/layout.rs` y `src/web/pages.rs`.
- CSP actualizada: `default-src 'none'; style-src 'unsafe-inline'; form-action 'self'; base-uri 'none'; frame-ancestors 'none'`. Siguen prohibidos `<script>`, `http://`, `https://`, `@import` y `fetch(`; las páginas son autocontenidas.
- El historial se lee del ledger append-only fuera del repo y se muestra más reciente primero, redactado; leerlo vacío no crea el archivo.
- `/resumen` usa `src/summary.rs` (git + checks + `export::render`), imprime Markdown determinista y registra una entrada `export` redactada solo tras validar refs y generar el resumen.
- `/explicar` muestra el dossier redactado exacto y un token derivado de SHA-256 de prefijo fijo + huella + dossier; el `POST` exige `consent=yes` y token/huella vigentes. Ante repositorio cambiado responde 409 sin leer caché ni abrir red; el envío usa `explain_cached` con `Consent::for_dossier`, validación estricta con citas y registra `explain` en el ledger.
- El servidor lee cabeceras y cuerpo POST según `Content-Length` (límite 4096 bytes), mantiene Host allowlist y responde 400/403/404/405/409/413/431/500 con cuerpos fijos.
- CLI: se añaden `export --from/--to` y `history`; ambos aceptan `--data-dir` con la misma prioridad que la web. `--explain --yes` y el panel también registran `explain` en el ledger. La salida de export es el Markdown PR determinista; history lista `[acción] detalle` más reciente primero.
- Contratos nuevos: `tests/web_pages_contract.rs` (7 tests) y `tests/cli_export_history_contract.rs` (4 tests); se actualizó la aserción CSP de `tests/web_contract.rs`. El servidor y los tests existentes siguen pasando.
- Verificación 2026-12-15: `cargo test --all-targets` → exit 0, 239 passed / 0 failed en 47 bloques; `tests/web_pages_contract.rs` 7/7, `tests/cli_export_history_contract.rs` 4/4, `tests/web_contract.rs` 26/26 y `tests/web_view_contract.rs` 6/6; `cargo fmt --all -- --check` y `cargo clippy --all-targets -- -D warnings` → exit 0.
- Límites vigentes: sin TUI ratatui, sin cobertura numérica ni `cargo audit` (herramientas no instaladas), sin PR. Los cambios de esta sesión quedan en el árbol de trabajo sin commit.

## Nota 2026-12-18 — SPA React/Vite, API JSON y arquitectura por capas

La decisión vigente reemplaza las vistas multipágina sin JS por una SPA React + TypeScript + Vite, manteniendo el contrato loopback y las garantías de seguridad:

- Backend por capas: `src/domain` (modelos puros y errores), `src/application` (casos de uso), `src/infrastructure` (adaptadores git, facts, caché, ledger, llm, redacción) y `src/interfaces` (`cli`, `panel`, `tui`, `web`). `src/lib.rs` declara las cuatro capas y conserva re-exports de compatibilidad.
- `src/interfaces/web/` contiene `api.rs` (API JSON), `server.rs` (listen loopback, Host allowlist, estáticos y fallback SPA), `http.rs` (parseo y límites), `html.rs`, `layout.rs`, `escape.rs`, `status.rs` y `config.rs`. Se eliminaron `app.rs` y `pages.rs` de la etapa multipágina.
- Frontend por features en `frontend/src/{app,shared,features/{radar,history,summary,explain}}`; enrutado con History API sin router externo; fuentes IBM Plex Sans y JetBrains Mono empaquetadas localmente (sin Google Fonts). La SPA se compila a `src/interfaces/web/static/` y `build.rs` la embebe en el binario.
- API: `GET /api/health`, `GET /api/radar`, `GET /api/history`, `GET /api/explain` (vista previa), `POST /api/explain` (consentimiento + token/huella; 409 si el repo cambió) y `POST /api/summary`. Los errores de API son JSON fijos y los 405 incluyen `Allow`.
- CSP de la SPA: solo recursos locales (`default-src 'self'`, scripts/estilos/fuentes propios, sin fuentes ni llamadas remotas); las páginas del frontend no llaman a FreeLLMAPI directo, solo a `/api/*`.
- TUI ratatui implementada en `src/interfaces/tui/` con menú [1]..[9], [h], [s], [q], refresco, edición de refs, vista previa de explicación y consentimiento. Se añadieron tests de caracterización con `TestBackend` y tests in-process del servidor para cubrir la API sin depender de matar el proceso hijo.
- CI: `.github/workflows/ci.yml` con backend Rust en `windows-latest` (fmt, clippy, tests, cobertura >= 80 % con `cargo llvm-cov`, `cargo audit`) y frontend en `ubuntu-latest` (npm ci, lint, typecheck, tests, build, npm audit).
- Verificación 2026-12-18: ver `VERIFICATION_REPORT.md` y `docs/tdd-evidence.md` (cobertura total de líneas 87,46 %; funciones 89,40 %; `cargo audit` exit 0 con 3 avisos permitidos en dependencias transitivas de `ratatui 0.28`: `paste` sin mantenimiento y dos avisos `unsound` de `lru 0.12.5`, sin vulnerabilidades).
- Límites vigentes: los avisos de auditoría anteriores siguen abiertos en dependencias transitivas; el umbral de cobertura se cumple sobre `--all-targets` y los archivos de test dentro de `src` cuentan para el total; la ventana TOCTOU local sigue aceptada. El PR y el merge a `main` se registran en GitHub.
