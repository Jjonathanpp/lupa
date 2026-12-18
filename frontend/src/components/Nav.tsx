import type { MouseEvent } from 'react';
import { isPlainLeftClick, navigate, usePathname } from '../router';

const NAV_ITEMS = [
  { path: '/', label: 'Radar', key: 'radar' },
  { path: '/historial', label: 'Historial', key: 'historial' },
  { path: '/resumen', label: 'Resumen PR', key: 'resumen' },
  { path: '/explicar', label: 'Explicación IA', key: 'explicar' },
] as const;

function follow(event: MouseEvent<HTMLAnchorElement>, to: string) {
  if (!isPlainLeftClick(event)) return;
  event.preventDefault();
  navigate(to);
}

export function Nav() {
  const pathname = usePathname();

  return (
    <nav className="nav" aria-label="Secciones">
      <a
        href="/"
        className="brand"
        aria-label="lupa - inicio"
        onClick={(event) => follow(event, '/')}
      >
        lupa
      </a>
      <div className="nav-links">
        {NAV_ITEMS.map((item) => (
          <a
            key={item.key}
            href={item.path}
            className={`nav-link ${pathname === item.path ? 'active' : ''}`}
            aria-current={pathname === item.path ? 'page' : undefined}
            onClick={(event) => follow(event, item.path)}
          >
            {item.label}
          </a>
        ))}
      </div>
    </nav>
  );
}
