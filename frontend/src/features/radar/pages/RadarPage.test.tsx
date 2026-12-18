import { render, screen } from '@testing-library/react'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { RadarPage } from '@/features/radar/pages/RadarPage'
import { api } from '@/shared/api/client'
import type { RadarCard } from '@/shared/types/api'

vi.mock('@/shared/api/client', () => ({ api: { radar: vi.fn() } }))
const mockedRadar = vi.mocked(api.radar)

function card(overrides: Partial<RadarCard> = {}): RadarCard {
  return {
    repo_id: '/repos/lupa',
    fingerprint: '0123456789abcdef',
    generated_at: '2026-01-01T10:00:00Z',
    from_cache: false,
    facts: {
      languages: [{ text: 'Rust', evidence: [{ path: 'Cargo.toml', line: 1 }] }],
      license: null,
      manifests: [],
      entry_points: [],
      start_commands: [],
      tests_detected: [],
      ci_detected: [],
      key_files: [],
      risks: [
        {
          kind: 'todo',
          message: 'TODO pendiente',
          severity: 'warn',
          evidence: [{ path: 'src/app.rs', line: 10 }],
        },
      ],
      folder_map: [],
      git: {
        branch: 'main',
        head: 'abc1234',
        head_full: 'abc1234567890',
        last_commit_subject: 'init',
        commit_count: 7,
        dirty: true,
      },
    },
    ...overrides,
  }
}

describe('RadarPage', () => {
  beforeEach(() => {
    mockedRadar.mockResolvedValue(card())
  })

  it('renders the radar card with its stats, citations and risks', async () => {
    render(<RadarPage />)

    expect(await screen.findByRole('heading', { name: /Radar lupa/ })).toBeInTheDocument()
    expect(screen.getByText('Rust')).toBeInTheDocument()
    expect(screen.getByText('Cargo.toml:1')).toBeInTheDocument()
    expect(screen.getByText('TODO pendiente')).toBeInTheDocument()
    expect(screen.getByText('src/app.rs:10')).toBeInTheDocument()
    expect(screen.getByText('caché miss')).toBeInTheDocument()
  })

  it('shows an error notice when the API fails', async () => {
    mockedRadar.mockRejectedValue(new Error('sin permisos'))
    render(<RadarPage />)

    expect(await screen.findByText('Error: sin permisos')).toBeInTheDocument()
  })
})
