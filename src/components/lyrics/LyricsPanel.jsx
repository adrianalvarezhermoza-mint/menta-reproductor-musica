import { memo, useEffect, useMemo, useRef, useState } from 'react'
import { activeLineIndex, findLyrics, parseLrc, pickLyrics } from '../../lib/lyrics'
import { playbackClock, usePlaybackClock } from '../../lib/playbackClock'
import { isPlayable } from '../../lib/recommendations'

function useLyrics(track) {
  const [result, setResult] = useState({ id: null, candidates: null, error: null })
  const real = isPlayable(track) && !track.mix

  useEffect(() => {
    if (!real) return
    let cancelled = false
    findLyrics(track.title, track.artist)
      .then((candidates) => !cancelled && setResult({ id: track.id, candidates, error: null }))
      .catch((err) => !cancelled && setResult({ id: track.id, candidates: null, error: err.message }))
    return () => {
      cancelled = true
    }
  }, [real, track?.id, track?.title, track?.artist])

  if (!track) return { status: 'idle' }
  if (track.mix) return { status: 'mix' }
  if (!real) return { status: 'demo' }
  if (result.id !== track.id) return { status: 'loading' }
  if (result.error) return { status: 'error', error: result.error }
  return { status: result.candidates.length ? 'ready' : 'missing', candidates: result.candidates }
}

// Solo esta lista se repinta con cada avance de la canción.
const SyncedLines = memo(function SyncedLines({ lines }) {
  const { position } = usePlaybackClock()
  const active = activeLineIndex(lines, position + 250) // pequeño adelanto: se lee antes de oírse
  const containerRef = useRef(null)
  const lineRefs = useRef([])
  const userScrollUntil = useRef(0)

  // Centra la línea activa salvo si acabas de hacer scroll a mano.
  useEffect(() => {
    const box = containerRef.current
    const line = lineRefs.current[active]
    if (!box || !line || Date.now() < userScrollUntil.current) return
    box.scrollTo({ top: line.offsetTop - box.clientHeight / 2 + line.clientHeight / 2, behavior: 'smooth' })
  }, [active])

  const pauseAutoScroll = () => {
    userScrollUntil.current = Date.now() + 4000
  }

  return (
    <div
      ref={containerRef}
      onWheel={pauseAutoScroll}
      onTouchMove={pauseAutoScroll}
      className="scroll-thin relative min-h-0 flex-1 overflow-y-auto px-5 py-[40%]"
    >
      <ol className="space-y-3">
        {lines.map((line, i) => (
          <li key={`${line.time}-${i}`} ref={(el) => (lineRefs.current[i] = el)}>
            <button
              type="button"
              onClick={() => playbackClock.seek(line.time)}
              className={`w-full rounded-lg text-left text-[1.15rem] leading-snug font-semibold tracking-tight transition-colors duration-300 ${
                i === active ? 'text-accent' : i < active ? 'text-fg-soft/45 hover:text-fg-soft' : 'text-fg-muted/70 hover:text-fg-soft'
              }`}
            >
              {line.text || '♪'}
            </button>
          </li>
        ))}
      </ol>
    </div>
  )
})

function Message({ children }) {
  return <p className="px-5 py-10 text-center text-sm leading-relaxed text-fg-muted">{children}</p>
}

export default function LyricsPanel({ track, onClose }) {
  const lyrics = useLyrics(track)
  const { duration, trackId } = usePlaybackClock()
  const knownDuration = trackId === track?.id && duration > 31_000 ? duration : 0
  const best = lyrics.status === 'ready' ? pickLyrics(lyrics.candidates, knownDuration) : null
  const synced = best?.synced
  const lines = useMemo(() => (synced ? parseLrc(synced) : null), [synced])

  return (
    <aside aria-label="Letras" className="glass flex w-72 shrink-0 flex-col overflow-hidden xl:w-80">
      <header className="flex items-start justify-between gap-3 border-b border-line px-5 pt-4 pb-3">
        <div className="min-w-0">
          <p className="text-xs font-medium tracking-wide text-accent uppercase">Letras</p>
          <p className="mt-0.5 truncate text-sm font-semibold text-fg">{track?.title ?? 'Nada sonando'}</p>
          {track && <p className="truncate text-xs text-fg-muted">{track.artist}</p>}
        </div>
        <button
          type="button"
          onClick={onClose}
          aria-label="Cerrar letras"
          className="-mr-2 rounded-full p-1.5 text-fg-muted transition-colors hover:bg-fg/[0.06] hover:text-fg"
        >
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" className="size-4" aria-hidden="true">
            <path d="m6 6 12 12M18 6 6 18" />
          </svg>
        </button>
      </header>

      {lyrics.status === 'idle' && <Message>Pon una canción para ver su letra.</Message>}
      {lyrics.status === 'demo' && <Message>Las canciones de ejemplo no tienen letra.</Message>}
      {lyrics.status === 'mix' && <Message>Las mezclas largas de NTS Channels no tienen letra.</Message>}
      {lyrics.status === 'loading' && <Message>Buscando la letra…</Message>}
      {lyrics.status === 'error' && <Message>No se pudo cargar la letra: {lyrics.error}</Message>}
      {lyrics.status === 'missing' && <Message>No encontramos la letra de esta canción.</Message>}
      {best?.instrumental && <Message>♪ Instrumental ♪</Message>}
      {best && !best.instrumental && lines && <SyncedLines key={track.id} lines={lines} />}
      {best && !best.instrumental && !lines && best.plain && (
        <div className="scroll-thin min-h-0 flex-1 overflow-y-auto px-5 py-5">
          <p className="mb-4 text-[11px] text-fg-muted">Letra sin sincronizar</p>
          <p className="text-base leading-relaxed whitespace-pre-line text-fg-soft">{best.plain}</p>
        </div>
      )}
    </aside>
  )
}
