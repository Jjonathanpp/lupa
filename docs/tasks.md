# Tareas — Hito 1: Radar sin IA

## Regla de partida

Antes de escribir código, leer `docs/ficha-spec.md`. Define el schema de la ficha,
las reglas de extracción, el contrato git, la huella y el menú. Sin eso, los tests
se escriben contra lo que se nos ocurra en el momento.

## 1. Bootstrap sin ambigüedad

El directorio `C:/Users/jonat/Documents/rust/lupa` **ya existe** y contiene notas.
Por eso NO se usa `cargo new`: falla si el directorio no está vacío. Se usa `cargo init`:

```powershell
Set-Location C:/Users/jonat/Documents/rust/lupa
cargo init --bin --name lupa
git init -b main
git config user.name "Jonas"
git config user.email "jonas@example.invalid"
```

## 2. Repo demo: ruta fija y contenido conocido

Ruta absoluta: `C:/Users/jonat/Documents/rust/lupa-demo`.
El README se escribe con esta numeración exacta porque los tests citan `README.md:6`
y `README.md:11`:

```text
1  # demo
2  Demo para probar Radar.
3  (vacía)
4  ## Arrancar
5  ```bash
6  cargo run
7  cargo test
8  ```
9  (vacía)
10 ## Pendiente
11 TODO: limpiar este ejemplo.
```

Comandos exactos de creación:

```powershell
$demo = "C:/Users/jonat/Documents/rust/lupa-demo"
New-Item -ItemType Directory -Force -Path "$demo/src","$demo/tests","$demo/.github/workflows" | Out-Null
git -C $demo init -b main
git -C $demo config user.name "Lupa Demo"
git -C $demo config user.email "lupa@example.invalid"
@'
# demo
Demo para probar Radar.

## Arrancar
```bash
cargo run
cargo test
```

## Pendiente
TODO: limpiar este ejemplo.
'@ | Set-Content "$demo/README.md"
@'
[package]
name = "demo"
version = "0.1.0"
edition = "2021"
license = "MIT"
'@ | Set-Content "$demo/Cargo.toml"
'MIT License' | Set-Content "$demo/LICENSE"
'lockfile placeholder' | Set-Content "$demo/Cargo.lock"
'fn main() {}' | Set-Content "$demo/src/main.rs"
@'
name: ci
on: [push]
jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - run: cargo test
'@ | Set-Content "$demo/.github/workflows/ci.yml"
git -C $demo add .
git -C $demo commit -m "init demo"
git -C $demo checkout -b feature
'// cambio' | Add-Content "$demo/src/main.rs"
git -C $demo commit -am "add change"
```

Resultado esperado: rama `feature`, 2 commits alcanzables desde HEAD, un TODO en
`README.md:11`, licencia MIT en `Cargo.toml:5` (manda el manifiesto, spec §4), `cargo run` en `README.md:6`.

## 3. Ciclo TDD #1 — ficha determinista

RED:
- [ ] Escribir `tests/integration/radar_deterministic.rs` con 3 tests:
  `radar_card_detects_rust_manifest_license_entrypoint_and_start_commands`,
  `radar_card_includes_git_facts`, `radar_card_detects_tests_ci_and_simple_risks`.
- [ ] Ejecutar `cargo test --test radar_deterministic -- --nocapture` y confirmar fallo
  por módulos inexistentes (no por error de sintaxis ni de fixture).
- [ ] Checkpoint: `test: reproducer for deterministic radar card`.

GREEN:
- [ ] Implementar dominio mínimo según `docs/ficha-spec.md`: `ids`, `evidence`,
  `facts`, `radar`, `errors`.
- [ ] Implementar `FactExtractor` y extractores de manifest, readme, tree, git_facts, risks.
- [ ] Implementar adaptador `GitProvider` con los comandos exactos del spec.
- [ ] Implementar `build_card` y `fingerprint`.
- [ ] Ejecutar el test en verde.
- [ ] Checkpoint: `feat: build deterministic radar card from repo facts`.

REFACTOR:
- [ ] `cargo fmt --all`.
- [ ] `cargo clippy --all-targets -- -D warnings`.
- [ ] `cargo llvm-cov --all-features --workspace --fail-under-lines 80`.
- [ ] Checkpoint: `refactor: split fact extractors and stabilize fingerprint`.

## 4. Ciclo TDD #2 — caché (S-005)

- [x] Test `second_visit_uses_cache_without_reextracting`: primera visita extrae,
  segunda visita lee JSON con `from_cache = true` y cero llamadas al extractor.
- [x] Test `fingerprint_changes_when_readme_content_changes_without_commit`.
- [x] Test `corrupt_cache_is_rebuilt_without_failing`: una ficha corrupta se recalcula.
- [x] Checkpoint RED: `test: reproducers for radar cache and content fingerprint` (`69ca22f`).
- [x] Checkpoint GREEN: `fix: cache radar cards by fingerprint with cheap invalidation` (`4177b8d`).

## 5. Cierre del hito

- [ ] Panel por líneas con menú [1][2][3] y mensajes de «no disponible en este hito».
- [ ] Test `startup_panel_shows_radar_and_unavailable_menu_message`.
- [ ] Evidencia real volcada en `docs/tdd-evidence.md` (RED y GREEN ejecutados).
- [ ] `docs/memory.md` actualizado con el estado final del hito.

## Agentes ECC disponibles en este entorno

- `tdd-guide` para el ciclo RED/GREEN.
- `rust-reviewer` para revisión de idioma Rust tras cada GREEN.
- `code-reviewer` para revisión general.
- `security-reviewer` antes del checkpoint final.
- `doc-updater` al cerrar el hito.
- La verificación completa se hace con la skill `verification-loop` (no con un comando `/verify`).