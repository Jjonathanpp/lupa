import { useEffect, useState } from 'react';
import { RadarCard } from '@/shared/types/api';
import { api } from '@/shared/api/client';
import { Nav } from '@/app/Nav';
import { Stat } from '@/shared/components/Stat';
import { ClaimsList } from '@/features/radar/components/ClaimsList';
import { RiskGroup } from '@/features/radar/components/RiskGroup';
import { FolderMap } from '@/features/radar/components/FolderMap';
import { Citation } from '@/features/radar/components/Citation';

export function RadarPage() {
  const [card, setCard] = useState<RadarCard | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let mounted = true;
    api.radar()
      .then((data) => {
        if (mounted) setCard(data);
      })
      .catch((err) => {
        if (mounted) setError(err.message);
      })
      .finally(() => {
        if (mounted) setLoading(false);
      });
    return () => { mounted = false; };
  }, []);

  if (loading) {
    return (
      <>
        <Nav />
        <main data-page="radar">
          <div className="loading" style={{ textAlign: 'center', padding: '3rem' }}>
            Cargando Radar…
          </div>
        </main>
      </>
    );
  }

  if (error || !card) {
    return (
      <>
        <Nav />
        <main data-page="radar">
          <div className="notice danger">Error: {error || 'No se pudo cargar la ficha'}</div>
        </main>
      </>
    );
  }

  const facts = card.facts;
  const git = facts.git;
  const shortFingerprint = card.fingerprint.slice(0, 12);
  const repoName = card.repo_id.split(/[/\\]/).filter(Boolean).pop() || card.repo_id;

  return (
    <>
      <Nav />
      <main data-page="radar" data-cache={card.from_cache ? 'hit' : 'miss'} data-fingerprint={card.fingerprint}>
        <header className="top">
          <h1>Radar <span className="repo-name">{repoName}</span></h1>
          <p className="meta">
            {card.repo_id} · generado {card.generated_at} · huella {shortFingerprint}
          </p>
          <div className="badges">
            <span className="badge">rama {git.branch}</span>
            <span className="badge">HEAD {git.head}</span>
            <span className={`badge ${git.dirty ? 'warn' : 'ok'}`}>
              {git.dirty ? 'con cambios sin confirmar' : 'limpio'}
            </span>
            <span className={`badge ${card.from_cache ? 'ok' : 'info'}`}>
              caché {card.from_cache ? 'hit' : 'miss'}
            </span>
          </div>
        </header>

        <div className="stats">
          <Stat value={facts.languages.length} label="lenguajes" />
          <Stat value={git.commit_count} label="commits" />
          <Stat value={facts.risks.length} label="riesgos" alert={facts.risks.length > 0} />
          <Stat value={facts.tests_detected.length > 0 ? 'sí' : 'no'} label="tests" />
          <Stat value={facts.ci_detected.length > 0 ? 'sí' : 'no'} label="ci" />
        </div>

        <div className="grid">
          <section>
            <h2>Stack</h2>
            <h3>Lenguajes</h3>
            <ClaimsList claims={facts.languages} />
            <h3>Licencia</h3>
            <ClaimsList claims={facts.license ? [facts.license] : []} emptyText="no detectado" />
            <h3>Manifiestos</h3>
            {facts.manifests.length === 0 ? (
              <p className="empty">no detectado</p>
            ) : (
              <ul>
                {facts.manifests.map((m, i) => (
                  <li key={i}>
                    {m.kind}
                    <Citation references={[{ path: m.path, line: m.line }]} />
                  </li>
                ))}
              </ul>
            )}
          </section>

          <section>
            <h2>Arranque</h2>
            <h3>Comandos</h3>
            <ClaimsList claims={facts.start_commands} asCode />
            <h3>Puntos de entrada</h3>
            <ClaimsList claims={facts.entry_points} asCode />
          </section>

          <section>
            <h2>Pruebas</h2>
            <ClaimsList claims={facts.tests_detected} />
          </section>

          <section>
            <h2>CI</h2>
            <ClaimsList claims={facts.ci_detected} />
          </section>

          <section>
            <h2>Archivos clave</h2>
            <ClaimsList claims={facts.key_files} asCode />
          </section>

          <RiskGroup risks={facts.risks} />

          <FolderMap nodes={facts.folder_map} />
        </div>

        <footer>
          Ficha determinista · sin IA · servida solo en tu equipo
        </footer>
      </main>
    </>
  );
}