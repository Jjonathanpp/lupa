import { useEffect } from 'react';
import { RadarPage } from './pages/Radar';
import { HistoryPage } from './pages/History';
import { SummaryPage } from './pages/Summary';
import { ExplainPage } from './pages/Explain';
import { navigate, usePathname } from './router';
import './styles/global.css';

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
