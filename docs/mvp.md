# MVP — Radar sin IA

## Definición

El primer entregable es un **Radar determinista**: al apuntar `lupa` a un repositorio,
genera una ficha con hechos extraídos del repo y de git, sin llamar a ningún modelo.

## Incluye

- Detección de lenguaje/manifiestos: `Cargo.toml`, `package.json`, `pyproject.toml`, `go.mod`, `Dockerfile`, `Makefile`.
- Licencia detectada con cita a archivo.
- Punto de entrada detectado con cita.
- Comandos de arranque inferidos del README y manifiestos.
- Hechos de git: rama, HEAD, último commit, cantidad de commits, estado `dirty`.
- Tests y CI detectados.
- Riesgos simples: TODO/FIXME, archivos grandes, falta de lockfile.
- Huella del repo y caché de la ficha.
- Vista web local: `lupa --repo <ruta> --serve [--port <0-65535>] [--data-dir <ruta>]` sirve la misma ficha en `127.0.0.1`, con citas y caché fuera del repo. Solo Host local comparado con el puerto enlazado real, cabeceras fijas y CRLF estricto en la petición; las lecturas tienen plazo total de 500 ms y por lectura de 100 ms. Ver `stories/S-021-serve-radar-web.md`.
- Pantalla Radar con menú: `[1] Explicar con IA`, `[2] Ver commits`, `[3] Comparar ramas`.
  En el hito 1 las tres opciones muestran un mensaje de «disponible en el hito 2/3»;
  ninguna ejecuta IA ni modifica el repo. Ver `docs/ficha-spec.md`, apartado 10.

## No incluye

- Explicación con IA (viene en el hito 2).
- Listado de commits ni diferencias (hito 3).
- Chequeos de secretos ni review de diffs (hitos 4 y 5).
- Resumen de PR (hito 6).

Nota: la vista web local sí está incluida (S-021). Su diseño visual quedó fijado por decisión del usuario y se registra en `docs/adr/0006-web-local-radar.md`.

## Criterios de aceptación

1. Con un repo demo con `Cargo.toml`, `README.md`, `LICENSE`, `src/main.rs`, CI y un TODO,
   la ficha contiene lenguaje Rust, licencia MIT, entrada `src/main.rs:1`, comando `cargo run`
   citado en `README.md`, rama `feature`, 2 commits y el riesgo TODO.
2. La segunda visita al mismo repo sirve la ficha de caché en disco validada (`data-cache="hit"`); cada GET revalida git, huella y redacción, así que un cambio del repo se refleja en el siguiente GET.
3. Si git o el repo no existen, el error es claro y no expone stack traces.
4. La ficha se muestra en la vista por líneas de la TUI y en la vista web local (`GET /` en `127.0.0.1`) sin necesidad de IA.

## Definition of Done

- Tests RED/GREEN/refactor documentados en `docs/tdd-evidence.md`, incluida la vista web S-021: primer par `a5d3baa`/`ebb9e75` y cierre final con RED `ef00fb7`, `3447dfb`, `3a059cb`, `dee4fa2`, `7825cce`, `9e65a46`, `4d9e607` y GREEN/refactor `89d4369`, `3d77e13`, `96534c8`, `fbae692`, `3496ec2`, `e30ae7f`, `54f29b7`, `1bf1ae8`. Última verificación: `cargo test --all-targets` → exit 0, 26 passed, 0 failed.
- `cargo fmt --all -- --check` y `cargo clippy --all-targets -- -D warnings` limpios.
- Cobertura >= 80% (`cargo llvm-cov --fail-under-lines 80`): NO EJECUTADA, `cargo llvm-cov` no está instalado.
- `cargo audit --deny warnings` limpio (mismo listado que `docs/plan.md`): NO EJECUTADA, `cargo audit` no está instalado.
- PR: NO EJECUTADO, `gh` no está instalado; los 17 commits de S-021 están en `main` local sin push.
- Verificación manual real con `--port 0`: STATUS1=200, HAS_RADAR=True, HAS_CITATION=True, CACHE1_MISS=True, CACHE2_HIT=True, FINGERPRINT_CHANGED=True, cabeceras fijas, BAD_HOST_403=True, NO_RADAR_IN_403=True, GOOD_HOST_200=True y PROC_STOPPED=True.
- Sin secretos ni endpoints remotos escritos en el código.
- Sin `println!`/`eprintln!` fuera de la capa de presentación controlada.