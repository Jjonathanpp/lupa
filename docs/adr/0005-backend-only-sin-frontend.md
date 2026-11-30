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

Aceptado originalmente; **superado por `0006-web-local-radar.md` solo en la capa de presentación**. El usuario pidió ver el Radar en navegador local y fijó el diseño visual de esa vista. El cierre final de esa vista (26 passed en `cargo test --all-targets` tras `1bf1ae8`, Host local con el puerto enlazado real, cabeceras fijas, caché revalidada, CRLF estricto, plazos de lectura y CLI sin panic por argumento no UTF-8) se documenta en `0006-web-local-radar.md` y en `docs/tdd-evidence.md`. El contexto histórico de esta decisión se mantiene: trabajo de backend/sistemas, panel por líneas y sin skills de diseño visual hasta que el usuario lo pidiera.