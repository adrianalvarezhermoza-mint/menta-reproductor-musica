import { useEffect, useRef, useState } from 'react'
import { getSavedKeys, hasDevKey, saveKeys } from '../../lib/apiKeys'
import { KeyIcon } from '../ui/Icons'

const FIELDS = [
  {
    id: 'lastfm',
    label: 'Last.fm',
    hint: 'Recomendaciones. Gratis en last.fm/api/account/create',
  },
  {
    id: 'youtube',
    label: 'YouTube Data API v3',
    hint: 'Canciones completas. Gratis en console.cloud.google.com',
  },
]

// Botón "Claves de API" con su panel desplegable hacia arriba. Las claves se
// guardan solo en este equipo (localStorage) y no van dentro del instalador.
export default function ApiKeysPanel({ highlight = false }) {
  const [open, setOpen] = useState(false)
  const [keys, setKeys] = useState(getSavedKeys)
  const rootRef = useRef(null)

  useEffect(() => {
    if (!open) return
    const onDown = (e) => !rootRef.current?.contains(e.target) && setOpen(false)
    const onKey = (e) => e.key === 'Escape' && setOpen(false)
    document.addEventListener('pointerdown', onDown)
    document.addEventListener('keydown', onKey)
    return () => {
      document.removeEventListener('pointerdown', onDown)
      document.removeEventListener('keydown', onKey)
    }
  }, [open])

  const onSubmit = (e) => {
    e.preventDefault()
    saveKeys(keys)
  }

  return (
    // Sin `relative`: el panel se ancla a la fila de Sidebar, no al botón.
    <div ref={rootRef}>
      <button
        type="button"
        onClick={() => setOpen((o) => !o)}
        aria-expanded={open}
        aria-label="Claves de API"
        title="Claves de API"
        className={`relative flex size-10 shrink-0 items-center justify-center rounded-xl transition-colors hover:bg-fg/[0.04] hover:text-fg ${
          highlight ? 'text-accent' : 'text-fg-muted'
        }`}
      >
        <KeyIcon className="size-5" />
        {highlight && <span aria-hidden="true" className="absolute top-2 right-2 size-2 rounded-full bg-accent" />}
      </button>

      {open && (
        <form
          role="dialog"
          aria-label="Claves de API"
          onSubmit={onSubmit}
          className="absolute bottom-full left-0 z-40 mb-2 w-72 rounded-2xl border border-line bg-surface p-4 shadow-2xl shadow-black/20"
        >
          <p className="mb-1 text-sm font-medium text-fg">Claves de API</p>
          <p className="mb-3 text-xs leading-relaxed text-fg-muted">
            Se guardan solo en este equipo. Nunca se suben ni van dentro del instalador.
          </p>
          {FIELDS.map(({ id, label, hint }) => (
            <label key={id} className="mb-3 block">
              <span className="block text-sm font-medium text-fg">{label}</span>
              <input
                type="password"
                autoComplete="off"
                spellCheck="false"
                value={keys[id]}
                onChange={(e) => setKeys((k) => ({ ...k, [id]: e.target.value }))}
                placeholder={hasDevKey(id) ? 'Usando la de .env.local' : 'Pega tu clave'}
                className="mt-1 w-full rounded-lg border border-line bg-fg/[0.03] px-2.5 py-1.5 font-mono text-xs text-fg outline-none focus:border-accent"
              />
              <span className="mt-1 block text-[11px] text-fg-muted">{hint}</span>
            </label>
          ))}
          <button
            type="submit"
            className="w-full rounded-xl bg-accent px-3 py-2 text-sm font-semibold text-surface transition-opacity hover:opacity-90"
          >
            Guardar y recargar
          </button>
        </form>
      )}
    </div>
  )
}
