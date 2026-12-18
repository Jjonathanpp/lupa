import { EvidenceRef } from '@/shared/types/api';

interface CitationProps {
  references: EvidenceRef[];
}

export function Citation({ references }: CitationProps) {
  if (references.length === 0) return null;

  return (
    <span className="cite">
      {references.map((ref, i) => (
        <span key={i}>
          {ref.path}{ref.line !== null && ref.line !== undefined ? `:${ref.line}` : ''}
        </span>
      ))}
    </span>
  );
}