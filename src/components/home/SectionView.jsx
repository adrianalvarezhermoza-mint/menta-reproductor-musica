import { useCallback, useEffect, useMemo, useRef, useState } from 'react'
import { pickRandom } from '../../lib/format'
import { CassetteButton, ShuffleButton } from '../ui/ShuffleButtons'
import TrackCard from './TrackCard'

// Textos y marco de la vista ampliada según la lista de origen.
const THEMES = {
  plain: { back: '← Inicio', title: '', more: '[ Cargar más ]', loading: '[ Sintonizando… ]', end: '[ Fin de la cinta ]' },
  vhs: {
    frame: 'vhs-view',
    back: '◀◀ Expulsar cinta',
    title: 'vhs-title font-mono uppercase',
    more: '[ ▶▶ Avanzar cinta ]',
    loading: '[ Rebobinando… ]',
    end: '[ Fin de la cinta ]',
  },
  terminal: {
    frame: 'terminal-view',
    back: '← exit',
    title: 'terminal-glow font-mono uppercase',
    more: '[ ./cargar_mas.sh ]',
    loading: '[ ejecutando… ]',
    end: '[ EOF ]',
  },
}

// Vista ampliada de una categoría ("Ver más"): las canciones de la fila más
// tandas nuevas que se piden al abrirla y con "Cargar más". Nada se cachea:
// al salir de la vista, su memoria se libera.
export default function SectionView({ section, loadMore, currentId, isPlaying, onPlay, onBack }) {
  const [extra, setExtra] = useState([])
  const [status, setStatus] = useState('idle') // idle | loading | error | done
  const [error, setError] = useState(null)
  const tracks = useMemo(() => [...section.tracks, ...extra], [section.tracks, extra])
  const tracksRef = useRef(tracks)
  useEffect(() => {
    tracksRef.current = tracks
  }, [tracks])

  const fetchMore = useCallback(async () => {
    setStatus('loading')
    try {
      const batch = await loadMore(tracksRef.current.map((t) => t.id))
      setExtra((prev) => [...prev, ...batch])
      setStatus(batch.length ? 'idle' : 'done')
    } catch (err) {
      setError(err.message)
      setStatus('error')
    }
  }, [loadMore])

  // Primera tanda al abrir la vista.
  const started = useRef(false)
  useEffect(() => {
    if (started.current) return
    started.current = true
    fetchMore()
  }, [fetchMore])

  const vhs = section.variant === 'vhs'
  const terminal = section.variant === 'terminal'
  const playRandom = () => onPlay(pickRandom(tracks, currentId), tracks)
  const theme = vhs ? THEMES.vhs : terminal ? THEMES.terminal : THEMES.plain

  const content = (
    <>
      <header className="mb-6 px-2.5">
        <div className="mb-3 flex items-center justify-between gap-4">
          <button
            type="button"
            onClick={onBack}
            className="font-mono text-xs font-bold tracking-widest text-fg-muted uppercase hover:text-accent"
          >
            {theme.back}
          </button>
          <div className="flex items-center gap-4">
            {vhs && (
              <span aria-hidden="true" className="vhs-osd hidden items-center gap-3 md:flex">
                <span className="flex items-center gap-1.5 text-fg/80">
                  <span className="size-1.5 rounded-full bg-rose-500" /> REC
                </span>
                <span>SP · CH 02</span>
                <span>TRACKING ▮▮▮▮▯</span>
              </span>
            )}
            {vhs ? (
              <CassetteButton onClick={playRandom} disabled={tracks.length === 0} />
            ) : (
              <ShuffleButton
                onClick={playRandom}
                disabled={tracks.length === 0}
                label={`Canción aleatoria de ${section.title}`}
              />
            )}
          </div>
        </div>
        {terminal && (
          <p aria-hidden="true" className="mb-1 font-mono text-[11px] text-fg-muted">
            menta@cybermint:~$ ls --mas ~/{section.id}
          </p>
        )}
        <h1 className={`text-3xl font-bold tracking-tight text-fg ${theme.title}`}>
          {vhs && <span className="vhs-osd mr-3 align-middle text-fg/70 [text-shadow:none]">▶ PLAY</span>}
          {section.title}
          {terminal && (
            <span aria-hidden="true" className="terminal-cursor">
              █
            </span>
          )}
        </h1>
        <p className={`mt-1 text-sm text-fg-muted ${vhs || terminal ? 'font-mono' : ''}`}>{section.description}</p>
      </header>

      <ul className="grid grid-cols-[repeat(auto-fill,minmax(10rem,1fr))] gap-1">
        {tracks.map((track) => {
          const isActive = track.id === currentId
          return (
            <TrackCard
              key={track.id}
              track={track}
              queue={tracks}
              isActive={isActive}
              isPlaying={isActive && isPlaying}
              onPlay={onPlay}
            />
          )
        })}
      </ul>

      <div className="mt-6 flex flex-col items-center gap-2 pb-4" aria-live="polite">
        {status === 'error' && <p className="text-sm text-danger">{error}</p>}
        {status === 'done' ? (
          <p className="font-mono text-xs tracking-widest text-fg-muted uppercase">{theme.end}</p>
        ) : (
          <button
            type="button"
            onClick={fetchMore}
            disabled={status === 'loading'}
            className="rounded-full border-2 border-dashed border-fg/20 px-6 py-2.5 font-mono text-sm font-bold tracking-widest text-fg-soft uppercase transition-colors hover:border-accent hover:text-accent disabled:opacity-60"
          >
            {status === 'loading' ? theme.loading : theme.more}
          </button>
        )}
        {vhs && (
          <p aria-hidden="true" className="vhs-osd mt-2">
            ◀◀ Rew · ▶ Play · FF ▶▶ — SP 1987
          </p>
        )}
      </div>
    </>
  )

  // Las vistas con temática llevan el marco en un contenedor que no hace
  // scroll (así el borde y el parpadeo quedan fijos) y la lista dentro.
  if (theme.frame) {
    return (
      <div className={`${theme.frame} relative min-w-0 flex-1 overflow-hidden`}>
        <main className="scroll-thin relative h-full overflow-y-auto px-3 py-6 sm:px-6">{content}</main>
      </div>
    )
  }
  return <main className="glass scroll-thin min-w-0 flex-1 overflow-y-auto px-3 py-6 sm:px-6">{content}</main>
}
