import { render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { ExplainPage } from '@/features/explain/pages/ExplainPage'
import { api } from '@/shared/api/client'

vi.mock('@/shared/api/client', () => ({
  api: { explainPreview: vi.fn(), explainSubmit: vi.fn() },
}))
const mockedPreview = vi.mocked(api.explainPreview)
const mockedSubmit = vi.mocked(api.explainSubmit)

describe('ExplainPage', () => {
  beforeEach(() => {
    mockedPreview.mockResolvedValue({
      fingerprint: 'abcdef1234567890',
      dossier: 'Dossier redactado de prueba',
      token: 'token-1',
    })
    mockedSubmit.mockResolvedValue({ validated: 'El repo usa Rust.\nNo lo sé.' })
  })

  it('requires explicit consent before submitting the dossier', async () => {
    const user = userEvent.setup()
    render(<ExplainPage />)

    expect(await screen.findByText('Dossier redactado de prueba')).toBeInTheDocument()
    const submit = screen.getByRole('button', { name: 'Generar explicación' })
    expect(submit).toBeDisabled()

    await user.click(screen.getByRole('checkbox'))
    expect(submit).toBeEnabled()
    await user.click(submit)

    expect(mockedSubmit).toHaveBeenCalledWith({
      consent: 'yes',
      token: 'token-1',
      fingerprint: 'abcdef1234567890',
    })
    expect(await screen.findByText('El repo usa Rust.')).toBeInTheDocument()
    expect(screen.getByText('No lo sé.')).toBeInTheDocument()
  })

  it('shows preview errors without allowing submission', async () => {
    mockedPreview.mockRejectedValue(new Error('FreeLLMAPI no disponible'))
    render(<ExplainPage />)

    expect(await screen.findByText('Error: FreeLLMAPI no disponible')).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Reintentar' })).toBeInTheDocument()
  })

  it('reloads the preview when retrying after an error', async () => {
    mockedPreview
      .mockRejectedValueOnce(new Error('FreeLLMAPI no disponible'))
      .mockResolvedValueOnce({ fingerprint: 'fp2', dossier: 'Dossier nuevo', token: 'tok2' })
    const user = userEvent.setup()
    render(<ExplainPage />)

    await user.click(await screen.findByRole('button', { name: 'Reintentar' }))

    expect(await screen.findByText('Dossier nuevo')).toBeInTheDocument()
    expect(mockedPreview).toHaveBeenCalledTimes(2)
  })
})
