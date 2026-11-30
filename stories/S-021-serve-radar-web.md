# S-021 — Ver la ficha Radar en el navegador local

## Estado

GREEN. Cierre funcional del hito 1; las puertas de cobertura y auditoría siguen pendientes.

- Primer RED: `cargo test --test web_contract -- --nocapture` → exit 1 por `error[E0432]: unresolved import lupa::web`. Commit `a5d3baa test: reproducer for local radar web view`. Primer GREEN/refactor: el mismo comando → exit 0, 20 passed, 0 failed. Commit `ebb9e75 feat: serve local radar card over loopback http`.
- Cierre — hardening: RED `ef00fb7` con 3 fallos (Host remoto aceptado, cabeceras ausentes y petición grande que bloquea); GREEN `89d4369`.
- Cierre — caché: RED `3447dfb` (misma huella antes y después de cambiar `README.md`); GREEN `3d77e13`.
- Cierre — parser: RED `3a059cb` (línea con solo LF devolvió `Ok`); GREEN/refactor `96534c8`.
- Cierre — Host con puerto efímero: RED `dee4fa2` (el Host real `127.0.0.1:<puerto>` se comparaba contra el puerto configurado `0` y devolvía 403); GREEN `fbae692` (comparación contra el puerto enlazado real).
- Cierre — petición lenta: RED `7825cce` (`slow_partial_request_does_not_block_next_get` bloqueó 3,15 s); GREEN `3496ec2` (plazo total de 500 ms y plazo por lectura de 100 ms).
- Cierre — cabeceras estrictas: RED `9e65a46` (`host_ignores_lines_after_header_end` y `parse_request_rejects_lf_in_request_line`); GREEN `e30ae7f` (Host solo antes de `\r\n\r\n` y LF en request line → 400).
- Cierre — CLI no UTF-8: RED `4d9e607` (podía causar panic); GREEN `54f29b7` (`parse_args_from` devuelve `argumento no válido`); `1bf1ae8` refinó la propagación de fallos de I/O del servidor.
- Verificación final: `cargo test --all-targets` → exit 0, 26 passed, 0 failed; `cargo fmt --all -- --check` → exit 0; `cargo clippy --all-targets -- -D warnings` → exit 0.
- Prueba manual real con `--port 0`: STATUS1=200, HAS_RADAR=True, HAS_CITATION=True, CACHE1_MISS=True, CACHE2_HIT=True, FINGERPRINT_CHANGED=True, CSP=default-src 'none'; style-src 'unsafe-inline'; base-uri 'none'; frame-ancestors 'none', NOSNIFF=nosniff, FRAME=DENY, BAD_HOST_403=True, NO_RADAR_IN_403=True, GOOD_HOST_200=True y PROC_STOPPED=True.
- Autor y committer de los 17 commits: Jjonathanpp <174202514+Jjonathanpp@users.noreply.github.com>, sin coautores. Publicados en `origin/main`; el cierre documental `a1df0b7` dejó `HEAD`, `main` y el remoto en el mismo SHA.
- NO EJECUTADO: `cargo llvm-cov` y `cargo audit` (herramientas no instaladas); sin PR (`gh` no instalado).
- Huecos conocidos: los helpers de `tests/support/snapshot.rs` silencian errores de lectura. En la ruta crítica del servidor web no quedan `let _ = `; fuera de ella quedan en `src/evidence.rs`, `src/main.rs` (flush del panel) y en helpers de test y limpieza de procesos.
- Alcance de esta evidencia: estado final tras `a1df0b7`; las verificaciones y la prueba manual se registraron tras `1bf1ae8`. Cobertura, auditoría y PR siguen NO EJECUTADOS.

## Historia

Como usuario quiero abrir la ficha Radar en mi navegador sin instalar frameworks,
para ver los hechos de un repo y sus citas `archivo:línea`.

## Contrato fijado antes de los tests

### CLI

`lupa --repo <ruta> --serve [--port <0-65535>] [--data-dir <ruta>]`

- `--repo` por defecto `.`. Se valida antes de abrir el puerto.
- `--port` por defecto `7878`. `0` deja que el sistema elija y se imprime el real.
- `--data-dir`: `LUPA_DATA_DIR`, o `LOCALAPPDATA/lupa` en Windows,
  o `XDG_DATA_HOME/lupa`, o `HOME/.local/share/lupa`. Si no hay ninguno o queda
  dentro del repo, error de configuración (código `4`) antes de crear nada.
- Línea de listo en stdout: `listening on 127.0.0.1:<puerto>`, escrita con `writeln!` y `flush`.
- Errores previos al arranque: una línea en stderr, código de `LupaError::exit_code()`.

### HTTP

| Caso | Estado | Cuerpo |
|---|---|---|
| `GET /` con Host local | 200 | HTML de la ficha |
| Host distinto de `localhost` o `127.0.0.1` | 403 | `forbidden\n`, sin HTML del Radar |
| otro método | 405 | `method not allowed\n` + cabecera `Allow: GET` |
| otra ruta | 404 | `not found\n` |
| petición > 8192 bytes | 431 | `request too large\n`; se drena con plazo corto |
| petición malformada, incluida línea con solo LF | 400 | `bad request\n` |
| fallo al construir la ficha | 500 | mensaje fijo según `LupaError`, sin datos del repo |

- Bind solo en `127.0.0.1`, sin archivos estáticos y sin subcomandos HTTP.
- Host aceptado: `localhost`, `127.0.0.1`, o cualquiera de esos con el puerto enlazado real. Con `--port 0` se compara contra el puerto elegido por el sistema, no contra `0`.
- `Connection: close`, `Cache-Control: no-store`, `Content-Length` exacto.
- Toda respuesta, incluidas las de error, lleva `X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY` y `Content-Security-Policy: default-src 'none'; style-src 'unsafe-inline'; base-uri 'none'; frame-ancestors 'none'`.
- El HTML trae `data-cache="miss|hit"` y `data-fingerprint="<64 hex>"` en `<main>`. Cada GET revalida la ficha; no hay ficha en memoria entre peticiones.
- `parse_request` exige CRLF en la línea de petición; una línea con solo LF responde 400. El Host se lee solo antes de `\r\n\r\n`. La lectura total de la petición tiene plazo de 500 ms y cada lectura de 100 ms; el drenaje de peticiones grandes tiene presupuesto de 200 ms.
- `serve` propaga el error de `accept` y los fallos de I/O de `shutdown` y `drain`; un fallo al atender escribe `error al atender la conexión` en stderr, sin rutas ni detalles del repo.
- Todo texto del repo y toda cita pasan por `escape_html` antes de interpolarse.
- Sin `<script>`, `@import`, `fetch(`, `http://` ni `https://`: la página no hace red.

### Criterios

1. La ficha muestra lenguaje, git, arranque y riesgos con citas `archivo:línea`.
2. La segunda visita sirve la ficha de caché en disco validada (`data-cache="hit"`); un cambio del repo se refleja en el siguiente GET.
3. Repo o git inválidos dan error claro de una línea, sin stack trace ni rutas.
4. Servir no escribe nada dentro del repo analizado.
5. Rutas desconocidas no leen ni devuelven contenido del repo.
6. Un Host distinto de los locales responde 403 sin HTML del Radar; toda respuesta lleva las cabeceras fijas.
7. Una línea de petición con solo LF responde 400; una petición lenta no bloquea el siguiente GET gracias al plazo total de 500 ms y al plazo por lectura de 100 ms.

## Fuera de alcance

IA, Ollama, escritura en el repo, subcomandos `commits`/`diff`/`review` y dependencias nuevas.
