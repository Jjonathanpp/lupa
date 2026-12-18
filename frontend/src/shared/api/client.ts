const API_BASE = '/api';

async function fetchJson<T>(endpoint: string, options?: RequestInit): Promise<T> {
  const res = await fetch(`${API_BASE}${endpoint}`, {
    headers: {
      'Content-Type': 'application/json',
      ...options?.headers,
    },
    ...options,
  });

  if (!res.ok) {
    const error = await res.json().catch(() => ({ error: res.statusText }));
    throw new Error(error.error || `HTTP ${res.status}`);
  }

  if (res.status === 204) {
    return undefined as T;
  }

  return res.json();
}

export const api = {
  radar: () => fetchJson<import('@/shared/types/api').RadarCard>('/radar'),

  history: () => fetchJson<import('@/shared/types/api').HistoryResponse>('/history'),

  summary: (from: string, to: string) =>
    fetchJson<import('@/shared/types/api').SummaryResponse>('/summary', {
      method: 'POST',
      body: JSON.stringify({ from, to }),
    }),

  explainPreview: () => fetchJson<import('@/shared/types/api').ExplainPreviewResponse>('/explain'),

  explainSubmit: (data: import('@/shared/types/api').ExplainSubmitRequest) =>
    fetchJson<import('@/shared/types/api').ExplainSubmitResponse>('/explain', {
      method: 'POST',
      body: JSON.stringify(data),
    }),

  health: () => fetchJson<{ status: string }>('/health'),
};
