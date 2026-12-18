import { useEffect } from 'react';
import { RadarPage } from '@/features/radar/pages/RadarPage';
import { HistoryPage } from '@/features/history/pages/HistoryPage';
import { SummaryPage } from '@/features/summary/pages/SummaryPage';
import { ExplainPage } from '@/features/explain/pages/ExplainPage';
import { navigate, usePathname } from './router';
import '@/shared/styles/global.css';

const ROUTES = new Set(['/', '/historial', '/resumen', '/explicar']);

function App() {
  const pathname = usePathname();

  useEffect(() => {
    if (!ROUTES.has(pathname)) navigate('/', { replace: true });
  }, [pathname]);

  if (pathname === '/historial') return <HistoryPage />;
  if (pathname === '/resumen') return <SummaryPage />;
  if (pathname === '/explicar') return <ExplainPage />;
  return <RadarPage />;
}

export default App;
