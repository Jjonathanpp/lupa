# Product brief — lupa

## Problema

Mirás muchos repositorios pero no tenés tiempo de leerlos. Te quedás con un párrafo del README
y después le preguntás a una IA «¿de qué va esto?». Además querés revisar cambios sin depender
de herramientas que no controlás.

## Usuario

Yo: desarrollador en formación, con base sólida en desarrollo de software y buenas prácticas,
aprendiendo Rust. Perfil backend/sistemas. Busco una herramienta de uso diario que también
sea una prueba técnica visible en mi CV.

## Trabajos que debe resolver

1. Al entrar a un repo desconocido, obtener en segundos: qué hace, cómo se corre y por dónde empezar.
2. Comparar ramas o commits y entender qué cambió.
3. Obtener una revisión automática con hallazgos concretos, sin ceder el control.
4. Guardar historial de revisiones para ver evolución y no repetir trabajo.

## Valor diferencial

- IA vía **FreeLLMAPI** en loopback: sin APIs de pago propias. El servicio corre en esta PC, pero enruta el dossier a proveedores gratuitos de terceros; no se envía el repo completo, solo un dossier redactado y acotado.
- IA **enjaulada**: solo lee y opina; nunca escribe, hace commit ni push.
- **Evidencia obligatoria**: cada afirmación cita un archivo; si no hay prueba, dice «no lo sé».
- **Caché por huella**: segunda visita al mismo repo es instantánea.

## No-objetivos (por ahora)

- Diseño frontend, web o visual. Ver ADR 0005.
- Auto-fix, auto-commit o auto-push.
- Proveedores de IA remotos de pago.
- Soporte para todos los lenguajes: primero Rust y manifiestos comunes.

## Métrica informal de éxito

Si abro `lupa` en un repo que nunca vi y en menos de 10 segundos sé qué es, cómo arrancarlo
y qué riesgos tiene, el producto cumple.