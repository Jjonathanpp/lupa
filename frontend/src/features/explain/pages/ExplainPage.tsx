import { useEffect, useState } from 'react';
import { ExplainPreviewResponse, ExplainSubmitRequest } from '@/shared/types/api';
import { api } from '@/shared/api/client';
import { Nav } from '@/app/Nav';
import { Button, LinkButton } from '@/shared/components/Button';
import { Notice } from '@/shared/components/Notice';

type ExplainStage = 'preview' | 'loading' | 'result' | 'error';

export function ExplainPage() {
  const [stage, setStage] = useState<ExplainStage>('preview');
  const [preview, setPreview] = useState<ExplainPreviewResponse | null>(null);
  const [validated, setValidated] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [consent, setConsent] = useState(false);

  useEffect(() => {
    let mounted = true;
    api.explainPreview()
      .then((data) => {
        if (mounted) setPreview(data);
      })
      .catch((err) => {
        if (mounted) setError(err.message);
      });
    return () => { mounted = false; };
  }, []);

  const handleSubmit = async (e: React.FormEvent<HTMLFormElement>) => {
    e.preventDefault();
    if (!preview || !consent) return;

    setStage('loading');
    setLoading(true);
    setError(null);
    setNotice(null);

    const payload: ExplainSubmitRequest = {
      consent: 'yes',
      token: preview.token,
      fingerprint: preview.fingerprint,
    };

    try {
      const data = await api.explainSubmit(payload);
      setValidated(data.validated);
      setStage('result');
      setNotice('Explicación generada, validada y registrada en el historial.');
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Error al generar la explicación');
      setStage('error');
    } finally {
      setLoading(false);
    }
  };

  const handleRetry = () => {
    setStage('preview');
    setConsent(false);
    setError(null);
    setNotice(null);
    setValidated(null);
    // Reload preview to get fresh token/fingerprint
    api.explainPreview().then(setPreview).catch((err) => setError(err.message));
  };

  if (!preview && !error && stage === 'preview') {
    return (
      <>
        <Nav />
        <main data-page="explicar">
          <div className="loading" style={{ textAlign: 'center', padding: '3rem' }}>
            Cargando vista previa…
          </div>
        </main>
      </>
    );
  }

  if (error && stage !== 'result') {
    return (
      <>
        <Nav />
        <main data-page="explicar">
          <div className="notice danger">Error: {error}</div>
          <div className="actions">
            <Button onClick={handleRetry} variant="secondary">Reintentar</Button>
            <LinkButton href="/" variant="secondary">Volver al Radar</LinkButton>
          </div>
        </main>
      </>
    );
  }

  const shortFingerprint = preview?.fingerprint.slice(0, 12) || '';

  if (stage === 'result' && validated !== null) {
    const lines = validated
      .split('\n')
      .map((l) => l.trim())
      .filter((l) => l.length > 0);

    return (
      <>
        <Nav />
        <main data-page="explicacion">
          <header className="page-head">
            <p className="eyebrow">Resultado</p>
            <h1>Explicación IA</h1>
            <p className="lead">
              Texto devuelto por el modelo local y validado contra el dossier: cada línea con cita
              no verificable se reemplazó por «no lo sé».
            </p>
          </header>

          {notice && <Notice variant="success">{notice}</Notice>}

          <section className="result-panel">
            <div className="result-head">
              <h2>Resultado validado</h2>
              <span className="badge ok">citas verificadas</span>
            </div>
            <div className="explanation">
              {lines.length === 0 ? (
                <p className="empty">no lo sé</p>
              ) : (
                lines.map((line, i) => <p key={i}>{line}</p>)
              )}
            </div>
          </section>

          <div className="actions">
            <Button onClick={handleRetry} variant="secondary">Pedir otra explicación</Button>
            <LinkButton href="/historial" variant="secondary">Ver historial</LinkButton>
            <LinkButton href="/" variant="secondary">Volver al Radar</LinkButton>
          </div>

          <footer>
            Explicación validada — servida solo en tu equipo
          </footer>
        </main>
      </>
    );
  }

  // Preview stage
  return (
    <>
      <Nav />
      <main data-page="explicar">
        <header className="page-head">
          <p className="eyebrow">IA local con citas estrictas</p>
          <h1>Explicación IA</h1>
          <p className="lead">
            Revisa el dossier redactado que se enviará a FreeLLMAPI en <code>127.0.0.1:31415</code>.
            FreeLLMAPI lo enruta a proveedores gratuitos de terceros, así que solo se envía si marcas la casilla.
            Cada afirmación sin cita verificable se muestra como «no lo sé».
          </p>
        </header>

        {error && <Notice variant="danger">{error}</Notice>}
        {notice && <Notice variant="warn">{notice}</Notice>}

        <section className="panel">
          <div className="result-head">
            <h2>Dossier que se enviará</h2>
            <span className="badge info">redactado</span>
          </div>
          <p className="meta">
            Huella {shortFingerprint} · límite 12.000 caracteres · sin rutas absolutas ni secretos conocidos
          </p>
          <pre className="dossier">{preview?.dossier}</pre>
        </section>

        <form className="form-card" onSubmit={handleSubmit}>
          <label className="check">
            <input
              type="checkbox"
              name="consent"
              value="yes"
              required
              checked={consent}
              onChange={(e) => setConsent(e.target.checked)}
            />
            <span>
              Acepto que lupa envíe este dossier redactado a FreeLLMAPI en
              <code>127.0.0.1:31415</code>, que lo enruta a proveedores gratuitos de terceros.
              Confirmo que revisé el contenido de arriba.
            </span>
          </label>
          <Button type="submit" isLoading={loading} disabled={!consent}>
            Generar explicación
          </Button>
        </form>

        <p className="meta">
          El modelo no escribe archivos, no hace commits y no hace push. La caché local evita reenviar el mismo dossier.
        </p>

        <footer>
          Explicación local con consentimiento — servida solo en tu equipo
        </footer>
      </main>
    </>
  );
}