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
