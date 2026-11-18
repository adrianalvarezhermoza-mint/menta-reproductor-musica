import { memo } from 'react'
import { albumTypeLabel } from '../../lib/format'
import CoverArt from '../ui/CoverArt'

// Tarjeta de álbum para rejillas (Buscar y Biblioteca).
function AlbumCard({ album, onOpen }) {
  return (
    <li>
      <button
        type="button"
        onClick={() => onOpen(album)}
        aria-label={`Abrir ${album.title} de ${album.artist}`}
        className="group w-full rounded-xl p-2.5 text-left transition-colors hover:bg-fg/[0.05]"
      >
        <CoverArt track={album} className="w-full rounded-lg shadow-lg shadow-fg/15" />
        <p className="mt-2.5 truncate text-sm font-medium text-fg">{album.title}</p>
        <p className="truncate text-xs text-fg-muted">
          {[album.year, albumTypeLabel(album.type), album.artist].filter(Boolean).join(' · ')}
        </p>
      </button>
    </li>
  )
}

export default memo(AlbumCard)
