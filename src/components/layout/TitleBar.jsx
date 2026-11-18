import { useEffect, useState } from 'react'
import { currentWindow } from '../../lib/desktop'

// Barra propia (la ventana no tiene decoraciones del sistema). Todo lo que
// lleva data-tauri-drag-region mueve la ventana; doble clic la maximiza.
// Los hijos decorativos usan pointer-events-none para no cortar el arrastre.
export default function TitleBar() {
  const [maximized, setMaximized] = useState(false)

  useEffect(() => {
    let unlisten
    let cancelled = false
    currentWindow().then(async (win) => {
      const sync = async () => {
        const value = await win.isMaximized()
        setMaximized(value)
        document.documentElement.classList.toggle('maximized', value)
      }
      await sync()
      const stop = await win.onResized(sync)
      if (cancelled) stop()
      else unlisten = stop
    })
    return () => {
      cancelled = true
      unlisten?.()
    }
  }, [])

  const run = (action) => currentWindow().then((win) => win[action]())

  return (
    <header data-tauri-drag-region className="flex h-9 shrink-0 select-none items-center justify-between pr-1 pl-3">
      <div className="pointer-events-none flex items-center gap-2 text-xs font-medium text-fg-muted">
        <img src="/icon.png" alt="" className="size-4 rounded" />
        Menta
      </div>
      <div className="flex items-center gap-0.5">
        <WindowButton label="Minimizar" onClick={() => run('minimize')}>
          <path d="M5 12h14" />
        </WindowButton>
        <WindowButton label={maximized ? 'Restaurar' : 'Maximizar'} onClick={() => run('toggleMaximize')}>
          {maximized ? <path d="M8 8h11v11H8zM5 16V5h11" /> : <rect x="5.5" y="5.5" width="13" height="13" rx="1.5" />}
        </WindowButton>
        <WindowButton label="Cerrar" danger onClick={() => run('close')}>
          <path d="m6 6 12 12M18 6 6 18" />
        </WindowButton>
      </div>
    </header>
  )
}

function WindowButton({ label, danger, onClick, children }) {
  return (
    <button
      type="button"
      onClick={onClick}
      aria-label={label}
      title={label}
      className={`grid h-7 w-9 place-items-center rounded-md text-fg-soft transition-colors ${
        danger ? 'hover:bg-rose-500 hover:text-white' : 'hover:bg-fg/[0.07]'
      }`}
    >
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.6" className="size-3.5" aria-hidden="true">
        {children}
      </svg>
    </button>
  )
}
