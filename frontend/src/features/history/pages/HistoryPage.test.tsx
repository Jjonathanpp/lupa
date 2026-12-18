import { render, screen } from '@testing-library/react'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { HistoryPage } from '@/features/history/pages/HistoryPage'
import { api } from '@/shared/api/client'

vi.mock('@/shared/api/client', () => ({ api: { history: vi.fn() } }))
const mockedHistory = vi.mocked(api.history)

describe('HistoryPage', () => {
  beforeEach(() => {
    mockedHistory.mockResolvedValue({
      entries: [
        { action: 'explain', detail: 'explicación antigua', hash: '111111111111aaaa' },
        { action: 'export', detail: 'main..HEAD resumen', hash: '222222222222bbbb' },
      ],
    })
  })

  it('lists newest entries first with readable labels', async () => {
    render(<HistoryPage />)

    const items = await screen.findAllByRole('listitem')
    expect(items).toHaveLength(2)
    expect(items[0]).toHaveTextContent('Resumen PR')
    expect(items[0]).toHaveTextContent('main..HEAD resumen')
    expect(items[1]).toHaveTextContent('Explicación IA')
    expect(items[1]).toHaveTextContent('explicación antigua')
    expect(screen.getByText('222222222222')).toBeInTheDocument()
  })

  it('shows the empty state with shortcuts', async () => {
    mockedHistory.mockResolvedValue({ entries: [] })
    render(<HistoryPage />)

    expect(await screen.findByText('Sin actividad todavía')).toBeInTheDocument()
    expect(screen.getByRole('link', { name: 'Generar explicación' })).toHaveAttribute('href', '/explicar')
  })
})
