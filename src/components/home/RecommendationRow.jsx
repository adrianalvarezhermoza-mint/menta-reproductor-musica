import { useRef } from 'react'
import { pickRandom } from '../../lib/format'
import { CassetteButton, ShuffleButton } from '../ui/ShuffleButtons'
import TrackCard from './TrackCard'

function SkeletonRow() {
  return (
    <div aria-hidden="true" className="flex gap-1 overflow-hidden">
      {Array.from({ length: 6 }, (_, i) => (
        <div key={i} className="w-40 shrink-0 p-2.5 sm:w-44">
          <div className="aspect-square w-full animate-pulse rounded-lg bg-fg/[0.05]" />
          <div className="mt-3 h-3 w-3/4 animate-pulse rounded bg-fg/[0.05]" />
          <div className="mt-2 h-2.5 w-1/2 animate-pulse rounded bg-fg/[0.04]" />
        </div>
      ))}
    </div>
  )
}

function RowMessage({ children, tone }) {
  return (
    <p
      role={tone === 'error' ? 'alert' : undefined}
      className={`mx-2.5 rounded-xl border px-4 py-3 text-sm ${
        tone === 'error' ? 'border-rose-500/25 bg-rose-500/[0.06] text-danger' : 'border-line text-fg-muted'
      }`}
    >
      {children}
    </p>
  )
}

// Flechas para desplazar el carrusel una "página" (útil sin rueda horizontal).
function ScrollButtons({ listRef }) {
  const scroll = (dir) => listRef.current?.scrollBy({ left: dir * listRef.current.clientWidth * 0.85, behavior: 'smooth' })
  const cls =
    'grid size-8 place-items-center rounded-full border border-line bg-surface text-fg-soft transition-colors hover:text-fg'
  return (
    <div className="hidden shrink-0 items-center gap-1 sm:flex">
      <button type="button" onClick={() => scroll(-1)} aria-label="Desplazar a la izquierda" className={cls}>
        ‹
      </button>
      <button type="button" onClick={() => scroll(1)} aria-label="Desplazar a la derecha" className={cls}>
        ›
      </button>
    </div>
  )
}

// Tarjeta final del carrusel que abre la vista ampliada de la categoría.
function SeeMoreCard({ onClick, title }) {
  return (
    <li className="w-40 shrink-0 snap-start p-2.5 sm:w-44">
      <button
        type="button"
        onClick={onClick}
        aria-label={`Ver más de ${title}`}
        className="grid aspect-square w-full place-items-center rounded-lg border-2 border-dashed border-fg/20 font-mono text-sm font-bold tracking-widest text-fg-soft uppercase transition-colors hover:border-accent hover:bg-accent/[0.06] hover:text-accent"
      >
        [ Ver Más ]
      </button>
    </li>
  )
}

export default function RecommendationRow({ section, queue, currentId, isPlaying, onPlay, onSeeMore }) {
  const headingId = `row-${section.id}`
  const vhs = section.variant === 'vhs'
  // Estilo terminal (CyberMint): el marco lo pone el panel que la contiene.
  const terminal = section.variant === 'terminal'
  const listRef = useRef(null)
  const hasTracks = section.tracks.length > 0
  // Aleatoria SOLO de esta lista: la cola es esta misma lista.
  const playRandom = () => onPlay(pickRandom(section.tracks, currentId), section.tracks)

  return (
    <section
      aria-labelledby={headingId}
      className={`[content-visibility:auto] [contain-intrinsic-size:auto_18rem] ${
        vhs ? 'vhs-row px-1.5 pt-4 pb-2' : ''
      }`}
    >
      <div className="mb-2 flex items-start justify-between gap-4 px-2.5">
        <div className="min-w-0">
          <h2
            id={headingId}
            className={`flex items-center gap-2.5 text-lg font-semibold tracking-tight text-fg ${
              vhs ? 'vhs-title font-mono uppercase' : terminal ? 'terminal-glow font-mono uppercase' : ''
            }`}
          >
            {terminal && <span aria-hidden="true">&gt;</span>}
            {vhs && (
              <span className="vhs-osd flex items-center gap-1.5 rounded-sm border border-fg/30 px-1.5 py-px text-fg/80 [text-shadow:none]">
                <span className="size-1.5 rounded-full bg-rose-500" aria-hidden="true" />
                PLAY ▸
              </span>
            )}
            {section.title}
            {terminal && (
              <span aria-hidden="true" className="terminal-cursor">
                █
              </span>
            )}
          </h2>
          <p className={`min-h-5 text-sm text-fg-muted ${terminal ? 'font-mono' : ''}`}>{section.description}</p>
        </div>
        <div className="flex shrink-0 items-start gap-3">
          {vhs ? (
            <CassetteButton onClick={playRandom} disabled={!hasTracks} />
          ) : (
            hasTracks && <ShuffleButton onClick={playRandom} label={`Canción aleatoria de ${section.title}`} />
          )}
          {hasTracks && <ScrollButtons listRef={listRef} />}
        </div>
      </div>
      {section.status === 'loading' && <SkeletonRow />}
      {section.status === 'error' && <RowMessage tone="error">{section.error}</RowMessage>}
      {section.status === 'empty' && (
        <RowMessage>No encontramos canciones nuevas para esta lista. Prueba a refrescar.</RowMessage>
      )}
      <ul ref={listRef} className="scroll-row -mx-1 flex snap-x snap-mandatory gap-1 overflow-x-auto px-1 pb-1">
        {section.tracks.map((track) => {
          const isActive = track.id === currentId
          return (
            <TrackCard
              key={track.id}
              track={track}
              queue={queue}
              isActive={isActive}
              isPlaying={isActive && isPlaying}
              onPlay={onPlay}
            />
          )
        })}
        {hasTracks && onSeeMore && <SeeMoreCard title={section.title} onClick={() => onSeeMore(section.id)} />}
      </ul>
      {vhs && (
        <div aria-hidden="true" className="mt-1 flex items-center justify-between px-2.5">
          <span className="vhs-osd">◀◀ Rew · ▶ Play · FF ▶▶</span>
          <span className="vhs-osd">SP 1987</span>
        </div>
      )}
    </section>
  )
}
