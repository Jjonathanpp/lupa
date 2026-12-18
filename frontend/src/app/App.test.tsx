import { render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import App from '@/app/App'
import { api } from '@/shared/api/client'

vi.mock('@/shared/api/client', () => ({
  api: {
    radar: vi.fn(),
    history: vi.fn(),
    summary: vi.fn(),
    explainPreview: vi.fn(),
    explainSubmit: vi.fn(),
    health: vi.fn(),
  },
}))

const mockedApi = vi.mocked(api)

describe('App', () => {
  beforeEach(() => {
    mockedApi.radar.mockResolvedValue({
      repo_id: '/tmp/demo',
      fingerprint: 'abcdef1234567890',
      generated_at: '2026-01-01T00:00:00Z',
      from_cache: true,
      facts: {
        languages: [],
        license: null,
        manifests: [],
        entry_points: [],
        start_commands: [],
        tests_detected: [],
        ci_detected: [],
        key_files: [],
        risks: [],
        folder_map: [],
        git: {
          branch: 'main',
          head: 'abc1234',
          head_full: 'abc1234567890',
          last_commit_subject: 'init',
          commit_count: 3,
          dirty: false,
        },
      },
    })
    mockedApi.history.mockResolvedValue({ entries: [] })
    mockedApi.explainPreview.mockResolvedValue({
      fingerprint: 'fp',
      dossier: 'dossier redactado',
      token: 'tok',
    })
  })

  it('renders the radar at / and navigates client-side to history', async () => {
    window.history.replaceState(null, '', '/')
    const user = userEvent.setup()
    render(<App />)

    expect(await screen.findByRole('heading', { name: /Radar/ })).toBeInTheDocument()
    expect(screen.getByText('demo')).toBeInTheDocument()

    await user.click(screen.getByRole('link', { name: 'Historial' }))

    expect(window.location.pathname).toBe('/historial')
    expect(await screen.findByRole('heading', { name: 'Historial' })).toBeInTheDocument()
  })

  it('redirects unknown routes back to the radar', async () => {
    window.history.replaceState(null, '', '/ruta-inexistente')
    render(<App />)

    expect(await screen.findByRole('heading', { name: /Radar/ })).toBeInTheDocument()
    expect(window.location.pathname).toBe('/')
  })

  it('shows the summary page for /resumen', async () => {
    window.history.replaceState(null, '', '/resumen')
    render(<App />)

    expect(await screen.findByRole('heading', { name: 'Resumen PR' })).toBeInTheDocument()
  })

  it('shows the explain page for /explicar', async () => {
    window.history.replaceState(null, '', '/explicar')
    render(<App />)

    expect(await screen.findByRole('heading', { name: 'Explicación IA' })).toBeInTheDocument()
    expect(await screen.findByText('dossier redactado')).toBeInTheDocument()
  })
})
