import { memo } from 'react'
import { STATIONS } from '../../lib/recommendations'
import { PauseIcon, PlayIcon } from '../ui/Icons'

// Frecuencia "de dial" de cada estación (decorativa).
const LOOK = {
  lofi: { freq: '88.1' },
  lane: { freq: '91.7' },
  lights: { freq: '104.3' },
  expansions: { freq: '107.9' },
}

// Decoración propia de cada estación (todo texto/CSS, sin imágenes).
function Decoration({ id }) {
  if (id === 'lane') {
    return (
      <>
        {/* Marca de agua ☮ grande y sutil, más un borde de símbolos de paz. */}
        <span
          aria-hidden="true"
          className="pointer-events-none absolute -right-8 -bottom-12 text-[11rem] leading-none text-accent/15 select-none"
        >
          ☮
        </span>
        <span
          aria-hidden="true"
          className="pointer-events-none absolute inset-x-5 bottom-2 overflow-hidden text-[10px] tracking-[0.6em] whitespace-nowrap text-accent/30 select-none"
        >
          {'☮ ✿ '.repeat(24)}
        </span>
      </>
    )
  }
  if (id === 'lights') {
    // Destellos de neón fucsia/cian: línea superior, línea inferior y halos.
    return (
      <>
        <span
          aria-hidden="true"
          className="pointer-events-none absolute inset-x-0 top-0 h-px bg-gradient-to-r from-[#22d3ee] via-[#e879f9] to-[#22d3ee]"
        />
        <span
          aria-hidden="true"
          className="pointer-events-none absolute inset-x-8 bottom-0 h-px bg-gradient-to-r from-transparent via-[#e879f9] to-transparent"
        />
        <span
          aria-hidden="true"
          className="pointer-events-none absolute -top-10 -right-10 size-40 rounded-full bg-[radial-gradient(circle,rgb(232_121_249/0.35),transparent_70%)]"
        />
      </>
    )
  }
  if (id === 'lofi') {
    return (
      <span
        aria-hidden="true"
        className="pointer-events-none absolute -right-2 -bottom-5 font-mono text-[5rem] leading-none text-accent/10 select-none"
      >
        ~zZ
      </span>
    )
  }
  return (
    <span
      aria-hidden="true"
      className="pointer-events-none absolute -right-3 -bottom-10 font-serif text-[9rem] leading-none text-accent/10 italic select-none"
    >
      ♪
    </span>
  )
}

function Equalizer({ on }) {
  return (
    <span className="eq text-accent" data-on={on} aria-hidden="true">
      <span />
      <span />
      <span />
      <span />
    </span>
  )
}

function StationCard({ station, index, state, onTune, onTogglePlay }) {
  const look = LOOK[station.id]
  const tuning = state === 'tuning'
  const onAir = state === 'playing' || state === 'paused'
  const label = tuning ? 'Sintonizando…' : state === 'playing' ? 'Pausar' : onAir ? 'Continuar' : 'Sintonizar'

  return (
    <li className={`nts-card nts-${station.id} flex min-h-52 flex-col p-5`}>
      <Decoration id={station.id} />

      <div className="relative flex items-center justify-between gap-3 font-mono text-[10px] font-bold tracking-[0.25em] text-fg-muted uppercase">
        <span>
          CH 0{index + 1} · {look.freq} FM
        </span>
        <span className="flex items-center gap-2">
          {onAir && <span className="text-accent">En el aire</span>}
          <Equalizer on={state === 'playing'} />
        </span>
      </div>

      <h3 className="nts-title relative mt-3 text-[1.7rem] leading-tight font-bold tracking-tight text-fg">
        {station.name}
        {station.id === 'lane' && <span className="ml-2 text-accent">☮</span>}
      </h3>
      <p className="relative mt-1 max-w-[34ch] text-sm leading-snug text-fg-soft">{station.tagline}</p>

      <div className="relative mt-auto flex items-end justify-between gap-3 pt-5">
        <ul className="flex flex-wrap gap-1.5">
          {station.tags.map((t) => (
            <li
              key={t}
              className="rounded-full border border-fg/15 px-2 py-0.5 font-mono text-[10px] tracking-wider text-fg-muted lowercase"
            >
              {t}
            </li>
          ))}
        </ul>
        <button
          type="button"
          onClick={onAir ? onTogglePlay : () => onTune(station.id)}
          disabled={tuning}
          aria-label={`${label} ${station.name}`}
          title={label}
          className="grid size-12 shrink-0 place-items-center rounded-full bg-accent text-on-accent shadow-lg shadow-black/25 transition-transform hover:scale-105 active:scale-95 disabled:opacity-60"
        >
          {tuning ? (
            <span className="size-4 animate-spin rounded-full border-2 border-on-accent/40 border-t-on-accent" />
          ) : state === 'playing' ? (
            <PauseIcon className="size-5" />
          ) : (
            <PlayIcon className="size-5" />
          )}
        </button>
      </div>
    </li>
  )
}

// Sección final de Inicio: 4 estaciones temáticas inspiradas en NTS Radio.
// `states` = { [id]: 'tuning' | 'playing' | 'paused' }.
function NtsChannels({ states, error, onTune, onTogglePlay }) {
  return (
    <section aria-labelledby="nts-heading" className="px-2.5">
      <div className="mb-3 flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1">
        <h2
          id="nts-heading"
          className="flex items-center gap-2.5 font-mono text-lg font-bold tracking-widest text-fg uppercase"
        >
          <span className="size-2 rounded-full bg-rose-500" aria-hidden="true" />
          NTS Channels
        </h2>
        <p className="text-sm text-fg-muted">Mixtapes de horas encadenadas. Todo suena completo desde YouTube.</p>
      </div>
      {error && <p className="mb-3 text-sm text-danger">{error}</p>}
      <ul className="grid gap-3 sm:grid-cols-2">
        {STATIONS.map((station, i) => (
          <StationCard
            key={station.id}
            station={station}
            index={i}
            state={states[station.id]}
            onTune={onTune}
            onTogglePlay={onTogglePlay}
          />
        ))}
      </ul>
    </section>
  )
}

export default memo(NtsChannels)
