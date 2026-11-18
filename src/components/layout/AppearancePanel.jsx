import { useEffect, useRef, useState } from 'react'
import usePreferences from '../../hooks/usePreferences'
import { surpriseBaseFor, THEMES } from '../../lib/themes'
import { PaletteIcon, SparkIcon } from '../ui/Icons'

const SURPRISE_HINT = {
  light: 'Colores pastel claros al azar.',
  mid: 'Tonos medios al azar con acento eléctrico.',
  dark: 'Colores oscuros al azar: neón, cyberpunk, OLED…',
}

function Swatch({ colors }) {
  return (
    <span
      aria-hidden="true"
      className="size-7 shrink-0 rounded-full border border-line"
      style={{ backgroundImage: `linear-gradient(135deg, ${colors[0]} 50%, ${colors[1]} 50%)` }}
    />
  )
}

// Botón "Personalizar" con su panel desplegable hacia arriba.
export default function AppearancePanel() {
  const { prefs, theme, set, surprise } = usePreferences()
  const [open, setOpen] = useState(false)
  const rootRef = useRef(null)

  // Se cierra al hacer clic fuera o con Escape.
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

  return (
    <div ref={rootRef} className="relative">
      <button
        type="button"
        onClick={() => setOpen((o) => !o)}
        aria-expanded={open}
        className="flex w-full items-center gap-2 rounded-xl px-2.5 py-2.5 text-sm font-medium text-fg-muted transition-colors hover:bg-fg/[0.04] hover:text-fg"
      >
        <PaletteIcon className="size-5 shrink-0" />
        Personalizar
        <Swatch colors={theme.swatch} />
      </button>

      {open && (
        <div
          role="dialog"
          aria-label="Personalizar"
          className="absolute bottom-full left-0 z-40 mb-2 w-72 rounded-2xl border border-line bg-surface p-4 shadow-2xl shadow-black/20"
        >
          <p className="mb-2 text-xs font-medium tracking-wide text-fg-muted uppercase">Tema</p>
          <div className="space-y-1" role="radiogroup" aria-label="Tema">
            {Object.entries(THEMES).map(([id, t]) => (
              <button
                key={id}
                type="button"
                role="radio"
                aria-checked={prefs.theme === id}
                onClick={() => set({ theme: id })}
                className={`flex w-full items-center gap-3 rounded-xl px-2 py-1.5 text-left text-sm transition-colors ${
                  prefs.theme === id ? 'bg-accent/10 font-medium text-fg' : 'text-fg-soft hover:bg-fg/[0.05]'
                }`}
              >
                <Swatch colors={t.swatch} />
                {t.label}
              </button>
            ))}
          </div>

          <button
            type="button"
            onClick={surprise}
            className={`mt-2 flex w-full items-center justify-center gap-2 rounded-xl border px-3 py-2 text-sm font-semibold transition-colors ${
              prefs.theme === 'surprise'
                ? 'border-accent/40 bg-accent/10 text-accent'
                : 'border-dashed border-accent/40 text-accent hover:bg-accent/10'
            }`}
          >
            <SparkIcon className="size-4" />
            {prefs.theme === 'surprise' ? '¡Otra sorpresa!' : 'Sorpresa'}
          </button>
          <p className="mt-2 text-center text-[11px] text-fg-muted">
            {SURPRISE_HINT[surpriseBaseFor(prefs)]}
          </p>

          <label className="mt-4 flex cursor-pointer items-start justify-between gap-3 border-t border-line pt-4">
            <span>
              <span className="block text-sm font-medium text-fg">Transparencia</span>
              <span className="block text-xs text-fg-muted">
                {prefs.transparency
                  ? 'Paneles translúcidos (opacidad pura, sin desenfoque).'
                  : 'Colores sólidos y planos: modo ahorro.'}
              </span>
            </span>
            <input
              type="checkbox"
              role="switch"
              checked={prefs.transparency}
              onChange={(e) => set({ transparency: e.target.checked })}
              className="peer sr-only"
            />
            <span
              aria-hidden="true"
              className="relative mt-0.5 h-5 w-9 shrink-0 rounded-full bg-fg/20 transition-colors peer-checked:bg-accent peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-accent after:absolute after:top-0.5 after:left-0.5 after:size-4 after:rounded-full after:bg-surface after:shadow after:transition-transform peer-checked:after:translate-x-4"
            />
          </label>
        </div>
      )}
    </div>
  )
}
