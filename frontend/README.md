# lupa — frontend

SPA React + TypeScript + Vite que consume la API JSON local de `lupa`.

## Estructura

```text
frontend/src/
├── app/                 # App, router sin dependencias y navegación (Nav)
├── shared/              # Reutilizable entre features
│   ├── api/client.ts    # Cliente fetch tipado para /api/*
│   ├── components/      # Button, Badge, Notice, Stat
│   ├── styles/          # Tokens y estilos globales
│   └── types/api.ts     # Contratos de la API JSON
├── features/
│   ├── radar/           # Radar: página, ClaimsList, RiskGroup, FolderMap, Citation
│   ├── history/         # Historial de actividad local
│   ├── summary/         # Resumen PR determinista (POST /api/summary)
│   └── explain/         # Explicación IA con consentimiento y vista previa
└── test/setup.ts        # Configuración de Vitest + Testing Library
```

## Scripts

| Comando | Descripción |
|---------|-------------|
| `npm run dev` | Servidor de desarrollo en `http://localhost:5173`; `/api` se proxya a `LUPA_WEB_URL` (por defecto `http://127.0.0.1:7878`) |
| `npm run build` | Typecheck + build de producción en `../src/interfaces/web/static` (embebido en el binario Rust) |
| `npm run test` | Tests de componentes y flujo con Vitest + Testing Library |
| `npm run lint` | ESLint con cero avisos permitidos |
| `npm run typecheck` | `tsc --noEmit` |

## Convenciones

- Sin router externo: `app/router.tsx` usa `history.pushState` y `popstate`.
- Sin fuentes remotas: IBM Plex Sans y JetBrains Mono se sirven desde el bundle.
- La IA nunca se llama directo desde el navegador: el frontend solo habla con `/api/*`.
- Tras cambiar el frontend, ejecuta `npm run build` y versiona `src/interfaces/web/static/`.
