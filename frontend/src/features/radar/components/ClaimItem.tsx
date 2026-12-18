import { Claim } from '@/shared/types/api';
import { Citation } from './Citation';

interface ClaimItemProps {
  claim: Claim;
  asCode?: boolean;
  label?: string;
}

export function ClaimItem({ claim, asCode = false, label }: ClaimItemProps) {
  return (
    <li>
      {label && <span style={{ color: 'var(--muted)', marginRight: '0.5rem' }}>{label}</span>}
      {asCode ? (
        <code>{claim.text}</code>
      ) : (
        claim.text
      )}
      <Citation references={claim.evidence} />
    </li>
  );
}