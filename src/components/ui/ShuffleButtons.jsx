import { ShuffleIcon } from './Icons'

// Botón "aleatoria" de la cabecera de cada lista.
export function ShuffleButton({ onClick, disabled, label }) {
  return (
    <button
      type="button"
      onClick={onClick}
      disabled={disabled}
      aria-label={label}
      title={label}
      className="flex h-8 items-center gap-1.5 rounded-full border border-line bg-surface px-3 text-xs font-semibold text-fg-soft transition-colors hover:border-accent/40 hover:text-accent disabled:opacity-40"
    >
      <ShuffleIcon className="size-3.5" />
      Aleatoria
    </button>
  )
}

// El cartucho VHS de la lista VCR Chronos: al pulsarlo suena una canción al
// azar de esa misma lista (sustituye al botón genérico).
export function CassetteButton({ onClick, disabled }) {
  return (
    <button
      type="button"
      onClick={onClick}
      disabled={disabled}
      aria-label="Reproducir una canción aleatoria de VCR Chronos"
      title="Insertar cinta: canción aleatoria de esta lista"
      className="group hidden shrink-0 rounded-md border border-fg/15 bg-surface px-2.5 py-1.5 shadow-sm transition-transform hover:-translate-y-0.5 hover:border-accent/50 active:translate-y-0 disabled:opacity-50 sm:block"
    >
      <span className="flex items-center gap-2 rounded-sm bg-fg/85 px-2 py-1">
        {[0, 1].map((i) => (
          <svg
            key={i}
            viewBox="0 0 20 20"
            aria-hidden="true"
            className="size-4 text-canvas transition-transform duration-700 group-hover:rotate-180"
          >
            <circle cx="10" cy="10" r="8.5" fill="none" stroke="currentColor" strokeWidth="1.5" />
            <circle cx="10" cy="10" r="2.5" fill="currentColor" />
            <path d="M10 1.5v5M10 13.5v5M1.5 10h5M13.5 10h5" stroke="currentColor" strokeWidth="1.5" />
          </svg>
        ))}
      </span>
      <span className="vhs-osd mt-1 block text-center text-[8px] group-hover:text-accent">▶ T-120 · Random</span>
    </button>
  )
}
