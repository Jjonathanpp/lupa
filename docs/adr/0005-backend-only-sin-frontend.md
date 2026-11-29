# ADR 0005 — Backend puro, sin diseno frontend por ahora

## Contexto

El usuario indico que todavia no quiere buscar skills o plugins de diseno frontend.

## Decision

Todas las decisiones seran de backend/sistemas. La interfaz sera una TUI de terminal
tratada como capa de presentacion funcional, no como trabajo de diseno visual.
No se instalaran ni se usaran skills de frontend, web, colores, tipografia ni maquetacion.

## Alternativas

- Diseno web o visual ahora: descartado por falta de herramientas y foco.
- CLI sin panel: descartado; el usuario eligio panel interactivo.

## Consecuencias

- Positivo: foco, velocidad y coherencia con el perfil backend del usuario.
- Negativo: no hay fase visual prevista. Solo se reconsidera si el usuario lo pide explicitamente.

## Estado

Aceptado. Se reconsidera solo si el usuario lo pide.