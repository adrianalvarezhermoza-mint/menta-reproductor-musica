import { memo } from 'react'
import CoverArt from '../ui/CoverArt'
import { PauseIcon, PlayIcon } from '../ui/Icons'

// memo: al cambiar la canción solo se repintan las dos tarjetas afectadas,
// no las ~32 de la pantalla.
function TrackCard({ track, queue, isActive, isPlaying, onPlay }) {
  const showPause = isActive && isPlaying

  return (
    <li className="w-40 shrink-0 snap-start sm:w-44">
      <button
        type="button"
        onClick={() => onPlay(track, queue)}
        aria-label={`${showPause ? 'Pausar' : 'Reproducir'} ${track.title} de ${track.artist}`}
        className={`group w-full rounded-xl p-2.5 text-left transition-colors hover:bg-fg/[0.05] ${
          isActive ? 'bg-accent/[0.07]' : ''
        }`}
      >
        <div className="relative">
          <CoverArt track={track} className="w-full rounded-lg shadow-lg shadow-fg/15" />
          <span
            className={`absolute right-2 bottom-2 grid size-10 place-items-center rounded-full bg-accent text-on-accent shadow-lg shadow-fg/15 transition-all duration-200 ${
              isActive
                ? 'translate-y-0 opacity-100'
                : 'translate-y-1.5 opacity-0 group-hover:translate-y-0 group-hover:opacity-100 group-focus-visible:translate-y-0 group-focus-visible:opacity-100'
            }`}
          >
            {showPause ? <PauseIcon className="size-4" /> : <PlayIcon className="size-4" />}
          </span>
        </div>
        <p className={`mt-2.5 truncate text-sm font-medium ${isActive ? 'text-accent' : 'text-fg'}`}>
          {track.title}
        </p>
        <p className="truncate text-xs text-fg-muted">{track.artist}</p>
      </button>
    </li>
  )
}

export default memo(TrackCard)
