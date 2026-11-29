# S-005 — Calcular huella del repo y cachear la ficha

## Historia

Como usuario que mira muchos repos, quiero que la segunda visita al mismo repo sea
instantánea y no repita el análisis.

## Criterios de aceptación

- La huella incluye HEAD, `dirty` y el **contenido** de manifiestos, README, LICENSE,
  entrypoints y archivos de CI.
- Un README modificado sin commit cambia la huella.
- Primera visita: extrae, guarda ficha y marca repo conocido.
- Segunda visita sin cambios: la ficha se lee de caché con `from_cache = true` y
  cero llamadas al extractor.
- Si la caché está corrupta, se recalcula y el programa sigue con código 5.
- El JSON cacheado pasa por la misma redacción que el dossier.

## Tests

- `second_visit_uses_cache_without_reextracting`.
- `fingerprint_changes_when_readme_content_changes_without_commit`.

## Estado

Todo.