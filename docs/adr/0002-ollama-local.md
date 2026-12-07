# ADR 0002 — Ollama local como unico proveedor de IA

## Contexto

El usuario quiere control total, privacidad y cero costos de API.

## Decision

Usar Ollama en `http://127.0.0.1:11434` con un modelo local configurable.
Si Ollama no esta disponible, el Radar determinista sigue funcionando.

## Alternativas

- API remotas de pago: mejor calidad, pero secreto, costo y dependencia externa.
- Sin IA: descartado; el usuario quiere explicacion automatica.

## Consecuencias

- Positivo: privacidad, sin claves, degradacion elegante.
- Negativo: calidad depende del modelo local; hay que limitar el dossier.

## Estado

Superado por `docs/adr/0009-freeellmapi-local.md` (2026-12-06). Se conserva como registro histórico.