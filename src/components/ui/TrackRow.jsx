import { memo } from 'react'
import { formatLength } from '../../lib/format'
import CoverArt from './CoverArt'
import { HeartIcon, PauseIcon, PlayIcon } from './Icons'

// Fila de canción para Buscar, Biblioteca y álbumes. memo: con listas largas,
// cambiar de canción solo repinta las dos filas afectadas.
// `compact` (dentro de un álbum): sin carátula ni columna de álbum, con duración.
function TrackRow({ track, index, queue, isActive, isPlaying, liked, compact, onPlay, onToggleLike, onOpenAlbum }) {
  const showPause = isActive && isPlaying
  const canOpenAlbum = !compact && onOpenAlbum && track.albumId

  return (
    <li
      className={`group flex items-center gap-3 rounded-xl px-2 py-1.5 transition-colors hover:bg-fg/[0.05] ${
        isActive ? 'bg-accent/[0.08]' : ''
      }`}
    >
      <button
        type="button"
        onClick={() => onPlay(track, queue)}
        aria-label={`${showPause ? 'Pausar' : 'Reproducir'} ${track.title} de ${track.artist}`}
        className="flex min-w-0 flex-1 items-center gap-3 text-left"
      >
        <span className="flex w-6 shrink-0 items-center justify-center text-xs text-fg-muted tabular-nums">
          <span className={isActive ? 'hidden' : 'group-hover:hidden'}>{index + 1}</span>
          <span className={`items-center justify-center text-accent ${isActive ? 'flex' : 'hidden group-hover:flex'}`}>
            {showPause ? <PauseIcon className="size-3.5" /> : <PlayIcon className="size-3.5" />}
          </span>
        </span>
        {!compact && <CoverArt track={track} className="size-10 shrink-0 rounded-md" />}
        <span className="min-w-0 flex-1">
          <span className={`block truncate text-sm font-medium ${isActive ? 'text-accent' : 'text-fg'}`}>
            {track.title}
          </span>
          <span className="block truncate text-xs text-fg-muted">{track.artist}</span>
        </span>
      </button>
      {!compact &&
        (canOpenAlbum ? (
          <button
            type="button"
            onClick={() => onOpenAlbum({ deezerAlbumId: track.albumId, title: track.album, artist: track.artist })}
            className="hidden w-1/3 truncate text-left text-xs text-fg-muted hover:text-accent hover:underline lg:block"
            title={`Abrir el álbum ${track.album}`}
          >
            {track.album}
          </button>
        ) : (
          <span className="hidden w-1/3 truncate text-xs text-fg-muted lg:block">{track.album}</span>
        ))}
      {compact && <span className="shrink-0 text-xs text-fg-muted tabular-nums">{formatLength(track.lengthMs)}</span>}
      <button
        type="button"
        onClick={() => onToggleLike(track)}
        aria-pressed={liked}
        aria-label={liked ? `Quitar ${track.title} de la Biblioteca` : `Guardar ${track.title} en la Biblioteca`}
        className={`shrink-0 rounded-full p-1.5 transition-colors ${
          liked ? 'text-accent' : 'text-fg-muted opacity-0 group-hover:opacity-100 hover:text-fg focus-visible:opacity-100'
        }`}
      >
        <HeartIcon filled={liked} className="size-4" />
      </button>
    </li>
  )
}

export default memo(TrackRow)
