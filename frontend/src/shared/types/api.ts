export interface EvidenceRef {
  path: string;
  line: number | null;
}

export interface Claim {
  text: string;
  evidence: EvidenceRef[];
}

export interface GitFacts {
  branch: string;
  head: string;
  head_full: string;
  last_commit_subject: string;
  commit_count: number;
  dirty: boolean;
}

export interface ManifestInfo {
  kind: string;
  path: string;
  line: number;
}

export interface FolderNode {
  path: string;
  note: string;
}

export interface RiskFacts {
  kind: RiskKind;
  message: string;
  severity: 'warn' | 'info';
  evidence: EvidenceRef[];
}

export type RiskKind =
  | 'todo'
  | 'large_file'
  | 'missing_lockfile'
  | 'secret'
  | 'binary'
  | 'generated'
  | 'vendor';

export interface RepoFacts {
  languages: Claim[];
  license: Claim | null;
  manifests: ManifestInfo[];
  entry_points: Claim[];
  start_commands: Claim[];
  tests_detected: Claim[];
  ci_detected: Claim[];
  key_files: Claim[];
  risks: RiskFacts[];
  folder_map: FolderNode[];
  git: GitFacts;
}

export interface RadarCard {
  repo_id: string;
  fingerprint: string;
  generated_at: string;
  from_cache: boolean;
  facts: RepoFacts;
}

export interface LedgerEntry {
  action: string;
  detail: string;
  hash: string;
}

export interface HistoryResponse {
  entries: LedgerEntry[];
}

export interface SummaryResponse {
  markdown: string;
  commits: number;
  files: number;
  findings: number;
}

export interface ExplainPreviewResponse {
  fingerprint: string;
  dossier: string;
  token: string;
}

export interface ExplainSubmitRequest {
  consent: 'yes';
  token: string;
  fingerprint: string;
}

export interface ExplainSubmitResponse {
  validated: string;
}

export interface ApiError {
  error: string;
  status: number;
}

export type RiskKindLabel = {
  [key in RiskKind]: string;
};

export const RISK_KIND_LABELS: RiskKindLabel = {
  todo: 'TODO / FIXME',
  large_file: 'Archivo grande',
  missing_lockfile: 'Lockfile faltante',
  secret: 'Secreto',
  binary: 'Binario',
  generated: 'Generado',
  vendor: 'Vendor',
};

export function riskKindLabel(kind: RiskKind): string {
  return RISK_KIND_LABELS[kind] || kind;
}

export function riskKindOrder(): RiskKind[] {
  return [
    'secret',
    'todo',
    'large_file',
    'missing_lockfile',
    'binary',
    'generated',
    'vendor',
  ];
}
