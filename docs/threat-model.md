# Modelo de amenazas — lupa

| Riesgo | Impacto | Mitigacion |
|---|---|---|
| Secreto incluido en el dossier | Fuga de credenciales | Redaccion obligatoria + preview + consentimiento |
| Prompt injection desde un README malicioso | La IA sigue instrucciones del repo | El prompt indica que el dossier es dato, no instruccion |
| Referencia de git maliciosa (`--upload-pack`) | Ejecucion no deseada | Validar refs, rechazar prefijo `-`, sin shell |
| Afirmacion inventada por el modelo | Desinformacion | StrictValidator: sin cita valida se convierte en «no lo se» |
| Cache desactualizada | Ficha mentirosa | Fingerprint con HEAD + manifiestos + README + archivos clave |
| Repo enorme | Cuelgue o gasto excesivo | Limites de archivos, lineas y caracteres |
| Logs con tokens o rutas sensibles | Exposicion | Sin secretos en logs; errores genericos al usuario |
| API key de FreeLLMAPI en codigo o git | Fuga de credenciales | Solo desde `LUPA_FREELLMAPI_KEY`; `.env` en `.gitignore`; nunca en errores, logs ni clave de cache |
| Dossier enviado a proveedores gratuitos de terceros | Fuga de contenido del repo | Redaccion + consentimiento explicito; el dossier se limita a 12.000 caracteres y se documenta que sale de la maquina |

## Superficie de escritura

Nula por diseno: no existe comando que modifique el repo analizado.
La unica escritura es el estado de `lupa` en su directorio de datos local.