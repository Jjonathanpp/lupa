# ADR 0001 — Git CLI antes que git2

## Contexto

Necesitamos leer estado, commits, refs y diffs en Windows sin dependencias nativas.

## Decision

Usar el binario `git` mediante `Command`, detras de `GitProvider`. Sin shell, sin `git2` por ahora.

## Alternativas

- `git2` / libgit2: mas potente, pero dependencia nativa y mas complejidad en Windows.
- Shell con Cmd/PowerShell: riesgos de inyeccion y parseo fragil.

## Consecuencias

- Positivo: cero dependencias nativas, facil de testear, coincide con uso diario.
- Negativo: hay que parsear salida de git con formatos estables (`-z`, `%x1f`).

## Estado

Aceptado.