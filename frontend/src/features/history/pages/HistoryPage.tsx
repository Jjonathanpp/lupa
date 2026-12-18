import { useEffect, useState } from 'react';
import { LedgerEntry, HistoryResponse } from '@/shared/types/api';
import { api } from '@/shared/api/client';
import { Nav } from '@/app/Nav';
import { Stat } from '@/shared/components/Stat';
import { LinkButton } from '@/shared/components/Button';

function shortHash(hash: string): string {
  return hash.slice(0, 12);
}

function actionKey(action: string): string {
  switch (action) {
    case 'explain': return 'explain';
    case 'export': return 'export';
    default: return 'other';
  }
}

function actionLabel(action: string): string {
  switch (action) {
    case 'explain': return 'Explicación IA';
    case 'export': return 'Resumen PR';
    case 'review': return 'Revisión';
    case 'checks': return 'Chequeos';
    default: return action;
  }
}

export function HistoryPage() {
  const [entries, setEntries] = useState<LedgerEntry[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let mounted = true;
    api.history()
      .then((data: HistoryResponse) => {
        if (mounted) setEntries(data.entries);
      })
      .catch((err) => {
        if (mounted) setError(err.message);
      })
      .finally(() => {
        if (mounted) setLoading(false);
      });
    return () => { mounted = false; };
  }, []);

  const explains = entries.filter((e) => e.action === 'explain').length;
  const exports = entries.filter((e) => e.action === 'export').length;

  if (loading) {
    return (
      <>
        <Nav />
        <main data-page="historial">
          <div className="loading" style={{ textAlign: 'center', padding: '3rem' }}>
            Cargando historial…
          </div>
        </main>
      </>
    );
  }

  if (error) {
    return (
      <>
        <Nav />
        <main data-page="historial">
          <div className="notice danger">Error: {error}</div>
        </main>
      </>
    );
  }

  return (
    <>
      <Nav />
      <main data-page="historial">
        <header className="page-head">
          <p className="eyebrow">Actividad local</p>
          <h1>Historial</h1>
          <p className="lead">
            Registro append-only guardado fuera del repositorio. Cada entrada lleva un hash de integridad;
            las líneas corruptas o incompletas se descartan al leer.
          </p>
        </header>

        <div className="stats">
          <Stat value={entries.length} label="entradas" />
          <Stat value={explains} label="explicaciones" />
          <Stat value={exports} label="resúmenes PR" />
        </div>

        {entries.length === 0 ? (
          <div className="empty-panel">
            <h2>Sin actividad todavía</h2>
            <p className="empty">
              Genera una explicación con consentimiento o un resumen de PR y aparecerá aquí.
            </p>
            <div className="actions">
              <LinkButton href="/explicar">Generar explicación</LinkButton>
              <LinkButton href="/resumen" variant="secondary">Crear resumen PR</LinkButton>
            </div>
          </div>
        ) : (
          <section>
            <h2>Entradas</h2>
            <ol className="history-list">
              {entries.slice().reverse().map((entry) => {
                const key = actionKey(entry.action);
                const label = actionLabel(entry.action);
                const hash = shortHash(entry.hash);
                return (
                  <li key={entry.hash} className="entry" data-action={entry.action}>
                    <span className={`entry-dot ${key}`} aria-hidden="true" />
                    <div className="entry-body">
                      <div className="entry-top">
                        <span className="action-pill">{label}</span>
                        <code className="entry-hash" title="hash de integridad">{hash}</code>
                      </div>
                      <p>{entry.detail}</p>
                    </div>
                  </li>
                );
              })}
            </ol>
          </section>
        )}

        <footer>
          Historial append-only — servido solo en tu equipo
        </footer>
      </main>
    </>
  );
}