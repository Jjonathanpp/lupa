import { render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { SummaryPage } from '@/features/summary/pages/SummaryPage'
import { api } from '@/shared/api/client'

vi.mock('@/shared/api/client', () => ({ api: { summary: vi.fn() } }))
const mockedSummary = vi.mocked(api.summary)

describe('SummaryPage', () => {
  beforeEach(() => {
    mockedSummary.mockResolvedValue({
      markdown: '## Resumen\n\n- cambio',
      commits: 1,
      files: 2,
      findings: 0,
    })
  })

  it('prefills refs from the query string and renders the markdown', async () => {
    window.history.replaceState(null, '', '/resumen?from=main&to=feature')
    const user = userEvent.setup()
    render(<SummaryPage />)

    const from = screen.getByLabelText('Desde (ref)')
    const to = screen.getByLabelText('Hasta (ref)')
    expect(from).toHaveValue('main')
    expect(to).toHaveValue('feature')

    await user.click(screen.getByRole('button', { name: 'Generar resumen' }))

    expect(mockedSummary).toHaveBeenCalledWith('main', 'feature')
    expect(await screen.findByText(/## Resumen/)).toBeInTheDocument()
    expect(window.location.search).toBe('?from=main&to=feature')
  })

  it('shows API errors', async () => {
    mockedSummary.mockRejectedValue(new Error('referencia inválida'))
    const user = userEvent.setup()
    window.history.replaceState(null, '', '/resumen?from=base&to=HEAD')
    render(<SummaryPage />)

    await user.click(screen.getByRole('button', { name: 'Generar resumen' }))

    expect(await screen.findByText('referencia inválida')).toBeInTheDocument()
  })
})
