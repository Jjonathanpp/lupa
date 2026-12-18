import { Claim } from '@/shared/types/api';
import { ClaimItem } from './ClaimItem';

interface ClaimsListProps {
  claims: Claim[];
  asCode?: boolean;
  emptyText?: string;
}

export function ClaimsList({ claims, asCode = false, emptyText = 'no detectado' }: ClaimsListProps) {
  if (claims.length === 0) {
    return <p className="empty">{emptyText}</p>;
  }

  return (
    <ul>
      {claims.map((claim, i) => (
        <ClaimItem key={i} claim={claim} asCode={asCode} />
      ))}
    </ul>
  );
}