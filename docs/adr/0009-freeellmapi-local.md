# ADR 0009 — FreeLLMAPI local como proveedor de IA

## Contexto

El hito 1 y el hito 2 se publicaron con Ollama como único proveedor (ADR 0002).
El usuario instaló FreeLLMAPI, una aplicación local OpenAI-compatible que
escucha en `http://127.0.0.1:31415` y enruta las peticiones a proveedores
gratuitos de terceros. Ollama no está instalado en esta PC, así que la prueba
real end-to-end nunca se pudo ejecutar con ese cliente.

FreeLLMAPI exige una API key propia (cabecera `Authorization: Bearer ...`) y
ofrece un modelo `auto` que elige y hace fallback entre modelos gratuitos. La
latencia y la disponibilidad varían, el cupo es compartido con OpenCode y la
app solo funciona con la aplicación abierta. No es un servicio de producción.

## Decisión

Reemplazar por completo el cliente Ollama por un cliente FreeLLMAPI en
`src/llm.rs`:

- Endpoint fijo `http://127.0.0.1:31415`; cualquier otro se rechaza antes de
  conectar.
- Modelo `auto` y prompt `v2`.
- `POST /v1/chat/completions` con `stream: false` y `temperature: 0`.
- La clave se lee solo de la variable de entorno `LUPA_FREELLMAPI_KEY` y solo
  cuando hay que enviar (fallo de caché); un acierto de caché no la lee. Una
  variable ausente, vacía, en blanco o con bytes fuera del rango gráfico ASCII
  imprimible falla con un
  mensaje fijo sin abrir conexión. La clave no entra en código, docs, git, logs,
  errores ni en la clave de caché.
- Plazo total de 120 s compartido por conectar, escribir y leer; el timeout de
  lectura se recalcula con el tiempo restante. Tope de respuesta de 1.000.000
  bytes.
- Parser estricto: solo `200` con `Content-Length` exacto y UTF-8 válido.
  Cualquier otra forma o contenido vacío se trata como servidor no disponible.
- Se conservan el consentimiento ligado al dossier, la redacción y el validador
  estricto. El dossier sigue viajando en su propio mensaje de usuario.

Los contratos se migraron a `tests/llm_contract.rs`; `src/ollama.rs` y
`tests/ollama_contract.rs` se eliminaron. `Cargo.toml` declara la nueva
`[[test]] llm_contract`.

## Alternativas

- Mantener Ollama: no está instalado y la prueba real nunca se ejecutó.
- API remota de pago: sigue descartada por costo, secreto y dependencia externa.
- Sin IA: descartada; el usuario quiere explicación automática.

## Consecuencias

- Positivo: el camino real se puede probar en esta PC; el router gratuito evita
  elegir modelo a mano.
- Negativo: el dossier seleccionado del repo sale de esta máquina hacia
  proveedores gratuitos de terceros. La redacción y el consentimiento reducen
  el riesgo, pero no lo eliminan. La disponibilidad y la latencia no están
  garantizadas y el cupo se comparte con OpenCode.
- La app no es un servicio de producción: la CLI depende de que FreeLLMAPI esté
  abierto y escuchando en loopback.

## Estado

Aceptado. Supera `docs/adr/0002-ollama-local.md`.
