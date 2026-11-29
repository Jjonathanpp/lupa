# Agentes y skills ECC — mapa de uso

ECC ya está instalado globalmente en `C:/Users/jonat/.config/opencode`.
Este archivo se carga como regla del proyecto: no invocar agentes ni skills de diseño
frontend hasta que el usuario lo pida.

## Agentes disponibles que usaremos

| Agente | Momento de uso |
|---|---|
| `planner` | Ya usado: generó el blueprint técnico. |
| `tdd-guide` | Antes de escribir cada test; garantiza RED/GREEN. |
| `build-error-resolver` | Solo si falla un build o hay errores de compilación. |
| `rust-reviewer` | Revisión de idioma Rust tras cada GREEN. |
| `code-reviewer` | Revisión general de cambios. |
| `security-reviewer` | Antes de cada checkpoint y del commit final. |
| `doc-updater` | Al cerrar hito: README, ADR y evidencia. |
| `e2e-runner` | Cuando la TUI tenga navegación real (hito 3). |

No existe un agente llamado `build`. No se usa.

## Skills ECC relevantes

- `tdd-workflow`: ciclo RED/GREEN/REFACTOR y reporte de evidencia.
- `rust-patterns` y `rust-testing`: estilo y tests idiomáticos.
- `security-review`: secretos, input, logs y errores.
- `story-lifecycle`: gestión de épicas e historias en archivos.
- `architecture-decision-records`: ADRs numerados.
- `strategic-compact` y `ck`: preservar contexto entre sesiones.
- `product-capability`: convertir la idea en requisitos.
- `verification-loop`: verificación completa (build, tipos, lint, tests, seguridad, diff).

## Comandos ECC útiles

- `/tdd`, `/plan`, `/code-review`, `/security`, `/e2e`.
- No existe el comando `/verify`: la verificación es la skill `verification-loop`.

## Regla de diseño vigente

No invocar agentes de diseño frontend ni skills visuales hasta que el usuario lo pida.