# Configuración de ejemplo — lupa

Ubicación real: `<data_dir>/lupa.toml`, con `data_dir = C:\Users\jonat\AppData\Roaming\lupa`.
En el hito 1 no se lee este archivo: se usan defaults embebidos y el ejecutable solo acepta `--repo`. El cargador mínimo queda para el hito 2.

```toml
version = 1
data_dir = "C:\\Users\\jonat\\AppData\\Roaming\\lupa"

[git]
binary = "git"
max_diff_bytes = 1048576
context_lines = 3

[radar]
auto_on_unknown = true
explain_policy = "ask"        # ask | never | always
strict = true
dossier_max_chars = 12000
max_files = 40
top_files = 3
risks = 5

[ai]
enabled = true
endpoint = "http://127.0.0.1:31415"
model = "auto"
prompt_version = "v2"
timeout_ms = 120000

[checks]
secrets = true
todo = true
large_files = true
large_file_kib = 500
run_tests = false

[privacy]
store_raw_diff = false
redact = ["(?i)api[_-]?key\\s*=\\s*\\S+", "(?i)password\\s*=\\s*\\S+"]
```

## Notas de privacidad

- El endpoint es local (`127.0.0.1:31415`), pero FreeLLMAPI enruta el dossier a proveedores gratuitos de terceros: el contenido seleccionado del repo sale de esta máquina. Se mantienen la redacción y el consentimiento.
- La API key no va en este archivo: se lee de la variable de entorno `LUPA_FREELLMAPI_KEY` y nunca se guarda en el repo.
- La ficha cacheada del hito 1 ya pasó por la redacción central. Diseño para el hito 2: la redacción se aplicará también antes de construir el dossier.
- Diseño para el hito 6: `store_raw_diff = false` evitará guardar el diff crudo en el historial.
- Cuando exista el cargador, un `endpoint` distinto de `http://127.0.0.1:31415` será error de configuración (código 4). Sin `LUPA_FREELLMAPI_KEY`, cuando hay que enviar (fallo de caché), la explicación falla con un mensaje fijo y no abre conexión; un acierto de caché no lee la clave.

Las claves de `[git]`, `[ai]` y `[checks]` son diseño de hitos posteriores: hoy no se leen ni se guardan.