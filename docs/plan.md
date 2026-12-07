# Plan de implementación — lupa

Volcado del blueprint generado por el agente `planner` de ECC, ajustado a la restricción
backend-only (ADR 0005).

## Principios rectores

- Windows/PowerShell. Proyecto en `C:/Users/jonat/Documents/rust/lupa`, repo demo separado.
- IA vía FreeLLMAPI en loopback únicamente (ADR 0009). Sin APIs de pago propias; la clave vive en `LUPA_FREELLMAPI_KEY`. FreeLLMAPI enruta el dossier a proveedores gratuitos de terceros.
- IA = solo lectura/opinión. No existe adaptador que escriba archivos, haga commit ni push.
- Radar determinista siempre disponible; IA es un botón explícito.
- Modo estricto anti-invención: cada afirmación cita un archivo; si no hay evidencia, «no lo sé».
- No enviar todo el repo: se envía un dossier compacto con presupuesto de caracteres.
- TDD: RED -> GREEN -> REFACTOR; cobertura >= 80%.
- Muchos archivos pequeños; dominio y aplicación no imprimen por consola.

## Arquitectura en capas

```text
TUI (terminal, sin diseño visual)
        |
Dominio: Repo, Commit, Diferencia, Hallazgo, Regla, Evidencia
        |
Aplicación: radar/, lupa/, shared/
        |
Adaptadores: git CLI | IA (FreeLLMAPI) | archivos/caché | configuración
```

## Componentes clave

- `FactExtractor`: extrae hechos del repo. Compartido por Radar y Lupa.
- `GitProvider`: solo lectura, implementado con `git` CLI sin shell.
- `RepoFingerprint`: huella del repo (HEAD + estado `dirty` + hash del contenido de manifiestos, README, LICENSE, entradas y CI). Ver `docs/ficha-spec.md`, apartado 9.
- `Dossier`: resumen compacto con evidencia, listo para el modelo.
- `StrictValidator`: convierte afirmaciones sin cita en «no lo sé».
- `RadarCache`, `DiffCache`, `ReviewStore`: persistencia local. El repo «conocido» se detecta por caché válida, sin registro aparte (D-13).

## Flujo de arranque

```text
lupa --repo <path>
  -> RepoId canonico
  -> RadarCache: ¿existe JSON válido para esta huella?
       no -> FactExtractor -> fingerprint -> build_card -> guardar JSON
       si -> leer JSON y forzar from_cache = true
  -> TUI abre pantalla Radar
  -> menu: [1] Explicar con IA  [2] Ver commits  [3] Comparar ramas
     (en el hito 1 muestran «no disponible todavía»; ver ficha-spec apartado 10)
```

## Flujo de explicación con IA

```text
[1] -> preview del dossier + consentimiento -> build_dossier
     -> AiEngine::explain_repo(strict=true) -> StrictValidator
     -> cache por fingerprint + dossier_hash + modelo + prompt_version
     -> render con citas
```

## Estructura de archivos prevista (recorte)

```text
lupa/
  Cargo.toml
  src/
    main.rs, lib.rs, cli.rs
    domain/       ids, evidence, facts, radar, git_model, finding, config_model, errors
    ports/        git, facts, ai, store, checks, clock
    application/  radar/*, lupa/*, shared/*
    infrastructure/ facts/*, git_cli/*, llm/*, checks/*, storage/*, config/*
    tui/          app, reducer, effects, events, widgets/*
  tests/
    support/, integration/, tui/
  docs/
  stories/
```

## Fases

| Hito | Semanas | Entregable |
|---|---|---|
| 1. Radar sin IA | 1-2 | FactExtractor, GitFacts, ficha, fingerprint, cache, pantalla Radar |
| 2. Explicación IA | 3 | dossier, payload FreeLLMAPI, StrictValidator, cache de explicación |
| 3. Commits/diffs | 4-5 | list_commits, compare_refs, diff, pantallas Commits/Compare/Diff |
| 4. Chequeos | 6 | secretos, TODO, grandes, lockfile, cargo test |
| 5. Review IA | 7-8 | review_diff, findings validados, degradación elegante |
| 6. PR y pulido | 9-12 | export Markdown, historial, colores ANSI, README/demo, cobertura |

## Riesgos y mitigaciones

- Cache obsoleta -> fingerprint incluye HEAD, manifiestos, README y archivos clave.
- Dossier filtra secretos -> redacción obligatoria, preview y consentimiento.
- Modelo inventa arquitectura -> StrictValidator: sin cita se convierte en «no lo sé».
- Repo muy grande -> límites de archivos, líneas y caracteres.
- Duplicación Radar/Lupa -> FactExtractor y GitProvider compartidos.
- TUI frágil -> render por líneas en el hito 1; reducer puro, TestBackend y eventos scripted cuando se adopte `ratatui` (hito 3).

## Comandos de verificación

```powershell
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo llvm-cov --all-features --workspace --fail-under-lines 80
cargo audit --deny warnings
```