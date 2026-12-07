# Notas de trabajo — lupa

Fecha: 2026-11-29.

## Estado de las preguntas

No quedan incógnitas abiertas. Todas las decisiones están en `docs/decisiones.md`.
El detalle ejecutable de la ficha está en `docs/ficha-spec.md`.

## Decisiones fijas (resumen)

- Nombre del proyecto: `lupa`. Dos modos: Radar y Lupa.
- Primera funcionalidad: Radar determinista. Commits y diffs pasan al hito 3.
- IA vía FreeLLMAPI en loopback (`127.0.0.1:31415`), sin APIs de pago. La clave vive solo en `LUPA_FREELLMAPI_KEY`; IA solo lee y opina. FreeLLMAPI enruta el dossier a proveedores gratuitos de terceros.
- Cada afirmación cita un archivo; si no hay evidencia, «no lo sé».
- Backend puro hasta nueva orden. Panel de terminal por líneas en el hito 1.
- Git vía CLI, refs validados, sin shell y sin `git2`.
- TDD con RED/GREEN/refactor y evidencia real.

## Recordatorios

- La IA nunca escribe archivos ni ejecuta git que modifique estado.
- Todo lo que se envíe al modelo debe pasar por redacción y consentimiento.
- Si no hay evidencia, la respuesta es «no lo sé».