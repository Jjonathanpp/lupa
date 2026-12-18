import { useState } from 'react';
import type { FormEvent } from 'react';
import { SummaryResponse } from '@/shared/types/api';
import { api } from '@/shared/api/client';
import { Nav } from '@/app/Nav';
import { Button, LinkButton } from '@/shared/components/Button';
import { Notice } from '@/shared/components/Notice';

function initialParams(): URLSearchParams {
  return new URLSearchParams(window.location.search);
}

export function SummaryPage() {
  const [params] = useState(initialParams);
  const [from, setFrom] = useState(params.get('from') || '');
  const [to, setTo] = useState(params.get('to') || 'HEAD');
  const [markdown, setMarkdown] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  const handleSubmit = async (e: FormEvent<HTMLFormElement>) => {
    e.preventDefault();
    const fromVal = from.trim();
    const toVal = to.trim();
    if (!fromVal || !toVal) return;

    const query = new URLSearchParams({ from: fromVal, to: toVal }).toString();
    window.history.replaceState(null, '', `/resumen?${query}`);
    setLoading(true);
    setError(null);
    setNotice(null);
    setMarkdown(null);

    try {
      const data: SummaryResponse = await api.summary(fromVal, toVal);
      setMarkdown(data.markdown);
      setNotice('Resumen generado y registrado en el historial.');
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Error al generar el resumen');
    } finally {
      setLoading(false);
    }
  };

  return (
    <>
      <Nav />
      <main data-page="resumen">
        <header className="page-head">
          <p className="eyebrow">Entrega</p>
          <h1>Resumen PR</h1>
          <p className="lead">
            Genera un resumen determinista en Markdown para el rango de refs: commits, archivos cambiados,
            hallazgos y plan de pruebas. No llama a IA.
          </p>
        </header>

        {error && <Notice variant="danger">{error}</Notice>}
        {notice && <Notice variant="success">{notice}</Notice>}

        <form className="form-card" onSubmit={handleSubmit}>
          <div className="field-row">
            <label className="field">
              <span>Desde (ref)</span>
              <input
                type="text"
                name="from"
                value={from}
                onChange={(e) => setFrom(e.target.value)}
                placeholder="main"
                maxLength={200}
                required
                spellCheck={false}
                autoComplete="off"
              />
            </label>
            <label className="field">
              <span>Hasta (ref)</span>
              <input
                type="text"
                name="to"
                value={to}
                onChange={(e) => setTo(e.target.value)}
                placeholder="HEAD"
                maxLength={200}
                required
                spellCheck={false}
                autoComplete="off"
              />
            </label>
          </div>
          <Button type="submit" isLoading={loading}>
            Generar resumen
          </Button>
        </form>

        {markdown && (
          <section className="result-panel">
            <div className="result-head">
              <h2>Vista previa</h2>
              <span className="badge ok">Markdown listo para copiar</span>
            </div>
            <pre className="summary-md">{markdown}</pre>
          </section>
        )}

        {markdown && (
          <div className="actions">
            <LinkButton href="/historial" variant="secondary">Ver historial</LinkButton>
            <LinkButton href="/" variant="secondary">Volver al Radar</LinkButton>
          </div>
        )}

        <footer>
          Resumen PR determinista — sin IA — servido solo en tu equipo
        </footer>
      </main>
    </>
  );
}
