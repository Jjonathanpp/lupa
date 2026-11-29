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
- Pantalla Radar con menú: `[1] Explicar con IA`, `[2] Ver commits`, `[3] Comparar ramas`.
  En el hito 1 las tres opciones muestran un mensaje de «disponible en el hito 2/3»;
  ninguna ejecuta IA ni modifica el repo. Ver `docs/ficha-spec.md`, apartado 10.

## No incluye

- Explicación con IA (viene en el hito 2).
- Listado de commits ni diferencias (hito 3).
- Chequeos de secretos ni review de diffs (hitos 4 y 5).
- Resumen de PR (hito 6).
- Cualquier diseño frontend o visual.

## Criterios de aceptación

1. Con un repo demo con `Cargo.toml`, `README.md`, `LICENSE`, `src/main.rs`, CI y un TODO,
   la ficha contiene lenguaje Rust, licencia MIT, entrada `src/main.rs:1`, comando `cargo run`
   citado en `README.md`, rama `feature`, 2 commits y el riesgo TODO.
2. La segunda visita al mismo repo no reextrae archivos: la ficha viene de caché.
3. Si git o el repo no existen, el error es claro y no expone stack traces.
4. La ficha se muestra en la pantalla Radar de la TUI sin necesidad de IA.

## Definition of Done

- Tests RED/GREEN/refactor documentados en `docs/tdd-evidence.md`.
- `cargo fmt --all --check` y `cargo clippy --all-targets -- -D warnings` limpios.
- Cobertura >= 80% (`cargo llvm-cov --fail-under-lines 80`).
- `cargo audit --deny warnings` limpio (mismo listado que `docs/plan.md`).
- Sin secretos ni endpoints remotos escritos en el código.
- Sin `println!`/`eprintln!` fuera de la capa de presentación controlada.