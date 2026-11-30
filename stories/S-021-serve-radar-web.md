# S-021 — Ver la ficha Radar en el navegador local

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
- Línea de listo en stdout: `listening on 127.0.0.1:<puerto>`.
- Errores previos al arranque: una línea en stderr, código de `LupaError::exit_code()`.

### HTTP

| Caso | Estado | Cuerpo |
|---|---|---|
| `GET /` | 200 | HTML de la ficha |
| otro método | 405 | `method not allowed\n` + cabecera `Allow: GET` |
| otra ruta | 404 | `not found\n` |
| petición > 8192 bytes | 431 | `request too large\n` |
| petición malformada | 400 | `bad request\n` |
| fallo al construir la ficha | 500 | mensaje fijo según `LupaError`, sin datos del repo |

- Bind solo en `127.0.0.1`, sin archivos estáticos y sin subcomandos HTTP.
- `Connection: close`, `Cache-Control: no-store`, `Content-Length` exacto.
- El HTML trae `data-cache="miss|hit"` y `data-fingerprint="<64 hex>"` en `<main>`.
- Todo texto del repo y toda cita pasan por `escape_html` antes de interpolarse.
- Sin `<script>`, `@import`, `fetch(`, `http://` ni `https://`: la página no hace red.

### Criterios

1. La ficha muestra lenguaje, git, arranque y riesgos con citas `archivo:línea`.
2. La segunda visita sirve la ficha cacheada (`data-cache="hit"`).
3. Repo o git inválidos dan error claro de una línea, sin stack trace ni rutas.
4. Servir no escribe nada dentro del repo analizado.
5. Rutas desconocidas no leen ni devuelven contenido del repo.

## Fuera de alcance

IA, Ollama, escritura en el repo, subcomandos `commits`/`diff`/`review` y dependencias nuevas.
