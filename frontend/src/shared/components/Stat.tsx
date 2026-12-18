interface StatProps {
  value: string | number;
  label: string;
  alert?: boolean;
}

export function Stat({ value, label, alert }: StatProps) {
  return (
    <div className={`stat ${alert ? 'alert' : ''}`}>
      <span className="stat-value">{value}</span>
      <span className="stat-label">{label}</span>
    </div>
  );
}