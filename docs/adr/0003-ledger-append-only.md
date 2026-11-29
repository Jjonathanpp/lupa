# ADR 0003 — Historial append-only

## Contexto

Queremos guardar revisiones y explicaciones sin perderlas al cerrar la terminal.

## Decisión

Un registro local append-only en JSONL, con escrituras atómicas y hash de contenido.
Cada línea es un evento con `timestamp`, `tipo`, `repo_id`, `fingerprint` y `hash`.
El hash encapsula la línea anterior para detectar escrituras incompletas.

## Alternativas

- Sobrescribir un JSON: simple, pero pierde historial.
- Base de datos embebida: más peso del necesario para el MVP.

## Consecuencias

- Positivo: auditable, simple, recupera escrituras incompletas.
- Negativo: requiere compactación eventual si crece mucho.

## Compactación

Al superar 10.000 entradas o 10 MiB, conservar las últimas 1.000 y reescribir el archivo
de forma atómica. Ver D-36 y D-37 en `docs/decisiones.md`.

## Estado

Aceptado **para el hito 6**. Sin impacto en el código del hito 1.