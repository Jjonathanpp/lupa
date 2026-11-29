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
endpoint = "http://127.0.0.1:11434"
model = "qwen2.5-coder:7b"
prompt_version = "v1"
timeout_ms = 60000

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

- El endpoint es local: no hay secretos ni APIs remotas.
- La ficha cacheada del hito 1 ya pasó por la redacción central. Diseño para el hito 2: la redacción se aplicará también antes de construir el dossier.
- Diseño para el hito 6: `store_raw_diff = false` evitará guardar el diff crudo en el historial.
- Cuando exista el cargador, un `endpoint` que no sea loopback será error de configuración (código 4).

Las claves de `[git]`, `[ai]` y `[checks]` son diseño de hitos posteriores: hoy no se leen ni se guardan.