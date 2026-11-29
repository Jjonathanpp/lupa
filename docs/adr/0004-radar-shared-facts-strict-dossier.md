# ADR 0004 — Radar y Lupa comparten hechos; IA con dossier estricto

## Contexto

Radar explica el repo; Lupa revisa un diff. Podrian duplicar extraccion y logica de IA.

## Decision

Un unico `FactExtractor` y un unico `GitProvider` alimentan ambos modos.
La IA recibe siempre un dossier compacto y un validador estricto con citas.

## Alternativas

- Enviar el repo completo al modelo: impreciso, caro y peligroso.
- Logicas separadas por modo: duplicacion y divergencia.

## Consecuencias

- Positivo: una sola fuente de verdad; afirmaciones verificables.
- Negativo: el validador puede convertir muchas respuestas en «no lo sé».

## Estado

Aceptado.