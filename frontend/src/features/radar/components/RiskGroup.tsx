import { RiskFacts, riskKindLabel, riskKindOrder } from '@/shared/types/api';
import { Citation } from './Citation';
import { Badge } from '@/shared/components/Badge';

const VISIBLE_RISKS = 8;

interface RiskGroupProps {
  risks: RiskFacts[];
}

export function RiskGroup({ risks }: RiskGroupProps) {
  if (risks.length === 0) {
    return <p className="empty">sin riesgos detectados</p>;
  }

  const orderedKinds = riskKindOrder();

  return (
    <section className="wide">
      <h2>Riesgos</h2>
      {orderedKinds.map((kind) => {
        const group = risks.filter((r) => r.kind === kind);
        if (group.length === 0) return null;

        const hasWarn = group.some((r) => r.severity === 'warn');
        const severity = hasWarn ? 'warn' : 'info';
        const visible = group.slice(0, VISIBLE_RISKS);
        const rest = group.slice(VISIBLE_RISKS);

        return (
          <div key={kind} className="group">
            <div className="group-head">
              <strong>{riskKindLabel(kind)}</strong>
              <span className="count">{group.length}</span>
              <Badge variant={severity}>{severity === 'warn' ? 'aviso' : 'info'}</Badge>
            </div>
            <ul>
              {visible.map((risk, i) => (
                <li key={i}>
                  {risk.message}
                  <Citation references={risk.evidence} />
                </li>
              ))}
            </ul>
            {rest.length > 0 && (
              <details>
                <summary>ver {rest.length} más</summary>
                <ul>
                  {rest.map((risk, i) => (
                    <li key={i}>
                      {risk.message}
                      <Citation references={risk.evidence} />
                    </li>
                  ))}
                </ul>
              </details>
            )}
          </div>
        );
      })}
    </section>
  );
}