import { FolderNode } from '@/shared/types/api';

interface FolderMapProps {
  nodes: FolderNode[];
}

export function FolderMap({ nodes }: FolderMapProps) {
  if (nodes.length === 0) return null;

  return (
    <section className="wide">
      <h2>Mapa de carpetas</h2>
      <ul className="chips">
        {nodes.map((node, i) => {
          const note = node.note.trim().replace(/[/\\]+$/, '');
          const showNote = note && note !== node.path;
          return (
            <li key={i}>
              <code>{node.path}</code>
              {showNote && <span>{note}</span>}
            </li>
          );
        })}
      </ul>
    </section>
  );
}