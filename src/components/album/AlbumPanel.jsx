import { useEffect, useState } from 'react'
import { getAlbum } from '../../lib/deezer'
import { albumTypeLabel, formatLength } from '../../lib/format'
import { cached } from '../../lib/storage'
import CoverArt from '../ui/CoverArt'
import { HeartIcon, PlayIcon } from '../ui/Icons'
import TrackRow from '../ui/TrackRow'

const WEEK = 7 * 24 * 3_600_000

// Un álbum no cambia: su lista de canciones se guarda una semana.
function useAlbum(deezerAlbumId) {
  const [state, setState] = useState({ id: null, data: null, error: null })

  useEffect(() => {
    let cancelled = false
    cached(`dz:album:${deezerAlbumId}`, WEEK, () => getAlbum(deezerAlbumId), (r) => r.tracks.length > 0)
      .then((data) => !cancelled && setState({ id: deezerAlbumId, data, error: null }))
      .catch((err) => !cancelled && setState({ id: deezerAlbumId, data: null, error: err.message }))
    return () => {
      cancelled = true
    }
  }, [deezerAlbumId])

  return state.id === deezerAlbumId ? state : { data: null, error: null }
}

// Panel lateral con el álbum completo. Se superpone al contenido (sin
// desenfoque: fondo casi opaco) y se cierra con ✕, Escape o clic fuera.
export default function AlbumPanel({
  summary,
  saved,
  likedIds,
  currentId,
  isPlaying,
  onPlay,
  onToggleLike,
  onToggleSave,
  onClose,
}) {
  const { data, error } = useAlbum(summary.deezerAlbumId)
  const album = data?.album ?? summary
  const tracks = data?.tracks ?? []
  const totalMs = tracks.reduce((sum, t) => sum + (t.lengthMs ?? 0), 0)

  useEffect(() => {
    const onKey = (e) => e.key === 'Escape' && onClose()
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [onClose])

  return (
    <div className="absolute inset-0 z-20 flex justify-end">
      <button type="button" aria-label="Cerrar álbum" onClick={onClose} className="flex-1 cursor-default bg-black/10" />
      <aside
        role="dialog"
        aria-label={`Álbum ${album.title ?? ''}`}
        className="album-panel flex h-full w-full max-w-md flex-col overflow-hidden rounded-2xl border border-panel-border bg-surface shadow-2xl shadow-black/25"
      >
        <header className="relative flex gap-4 border-b border-line p-5">
          <CoverArt track={album} className="size-28 rounded-lg shadow-lg shadow-fg/20" />
          <div className="min-w-0 flex-1 pr-6">
            <p className="font-mono text-[10px] font-bold tracking-[0.25em] text-accent uppercase">
              {albumTypeLabel(album.type)}
            </p>
            <h2 className="mt-1 line-clamp-2 text-xl leading-tight font-bold text-fg">{album.title}</h2>
            <p className="mt-0.5 truncate text-sm text-fg-soft">{album.artist}</p>
            <p className="mt-1 text-xs text-fg-muted">
              {[album.year, tracks.length ? `${tracks.length} canciones` : null, totalMs ? formatLength(totalMs) : null]
                .filter(Boolean)
                .join(' · ')}
            </p>
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label="Cerrar"
            className="absolute top-3 right-3 rounded-full p-1.5 text-fg-muted transition-colors hover:bg-fg/[0.06] hover:text-fg"
          >
            ✕
          </button>
        </header>

        <div className="flex items-center gap-2 px-5 py-3">
          <button
            type="button"
            onClick={() => onPlay(tracks[0], tracks)}
            disabled={tracks.length === 0}
            className="flex items-center gap-2 rounded-full bg-accent px-5 py-2 text-sm font-semibold text-on-accent transition-transform hover:scale-[1.03] active:scale-[0.98] disabled:opacity-40"
          >
            <PlayIcon className="size-4" />
            Reproducir álbum
          </button>
          <button
            type="button"
            onClick={() => onToggleSave(album)}
            aria-pressed={saved}
            className={`flex items-center gap-1.5 rounded-full border px-4 py-2 text-sm font-medium transition-colors ${
              saved ? 'border-accent/40 bg-accent/10 text-accent' : 'border-line text-fg-soft hover:text-fg'
            }`}
          >
            <HeartIcon filled={saved} className="size-4" />
            {saved ? 'Guardado' : 'Guardar'}
          </button>
        </div>

        <div className="scroll-thin min-h-0 flex-1 overflow-y-auto px-3 pb-4">
          {error && <p className="px-2 py-6 text-sm text-danger">No se pudo cargar el álbum: {error}</p>}
          {!data && !error && <p className="px-2 py-6 text-sm text-fg-muted">Cargando canciones…</p>}
          <ol className="space-y-0.5">
            {tracks.map((track, i) => {
              const isActive = track.id === currentId
              return (
                <TrackRow
                  key={track.id}
                  track={track}
                  index={i}
                  queue={tracks}
                  compact
                  isActive={isActive}
                  isPlaying={isActive && isPlaying}
                  liked={likedIds.has(track.id)}
                  onPlay={onPlay}
                  onToggleLike={onToggleLike}
                />
              )
            })}
          </ol>
        </div>
      </aside>
    </div>
  )
}
