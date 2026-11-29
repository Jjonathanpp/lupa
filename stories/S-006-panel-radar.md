# S-006 — Panel Radar con menú [1][2][3]

## Historia

Como usuario, quiero ver la ficha en un panel de terminal con un menú visible,
para decidir qué hacer después sin salir del programa.

## Criterios de aceptación

- El panel muestra la ficha en el orden fijo de `docs/ficha-spec.md`.
- Las opciones [1], [2] y [3] existen pero en el hito 1 muestran mensaje de
  «disponible en el hito 2» o «disponible en el hito 3».
- Los mensajes de no disponible salen por stdout con código 0; no son error.
- `q` sale con código 0; `r` redibuja la ficha.
- El render es por líneas: no se usa `ratatui` ni ninguna librería de diseño.
- Ninguna opción modifica el repo analizado ni lanza IA.

## Tests

- `startup_panel_shows_radar_and_unavailable_menu_message`.

## Estado

Todo.