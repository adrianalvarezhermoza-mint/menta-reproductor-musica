import { useRef, useState } from 'react'
import useDominantColor from '../../hooks/useDominantColor'
import usePlayback from '../../hooks/usePlayback'
import usePreferences from '../../hooks/usePreferences'
import CoverArt from '../ui/CoverArt'
import {
  EyeIcon,
  HeartIcon,
  LyricsIcon,
  NextIcon,
  PauseIcon,
  PlayIcon,
  PrevIcon,
  VolumeIcon,
} from '../ui/Icons'
import VideoDock from './VideoDock'

const MINT = '#a7f3d0'

function formatTime(ms) {
  const s = Math.floor(ms / 1000)
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`
}

export default function PlayerBar({
  track,
  isPlaying,
  liked,
  lyricsOpen,
  onToggleLyrics,
  onToggleLike,
  onTogglePlay,
  onPrev,
  onNext,
}) {
  const [volume, setVolume] = useState(70)
  const dockRef = useRef(null)
  const { prefs, theme, set } = usePreferences()
  const { position, duration, status, source, notice, seek } = usePlayback(track, isPlaying, volume, onNext, dockRef)
  const coverGlow = useDominantColor(track?.cover, track?.palette?.[0] ?? MINT)
  // El tema Sorpresa impone su propio color de glow (y más intenso).
  const glow = theme.glow ?? coverGlow

  const progress = duration ? Math.min(100, (position / duration) * 100) : 0
  const youtube = Boolean(track) && source === 'youtube'

  return (
    <div className="relative shrink-0">
      {/* Mini-reproductor de YouTube, siempre montado para reutilizar el mismo
          iframe. Ocultarlo no detiene el audio: ver nota en el README. */}
      <VideoDock dockRef={dockRef} visible={youtube && prefs.showVideo} isPlaying={isPlaying} />

      {/* Glow ambiental: un único degradado radial sin filter:blur, confinado
          al área del reproductor. El color se interpola vía @property --glow. */}
      <div
        aria-hidden="true"
        className={`pointer-events-none absolute -inset-x-2 -top-8 -bottom-2 ${
          track ? (isPlaying ? 'opacity-100' : 'opacity-50') : 'opacity-0'
        }`}
        style={{
          '--glow': glow,
          transition: '--glow 700ms ease, opacity 700ms ease',
          backgroundImage:
            'radial-gradient(ellipse 55% 75% at 50% 70%, color-mix(in srgb, var(--glow) var(--glow-mix), transparent), transparent 75%)',
        }}
      />

      <footer
        aria-label="Reproductor"
        className="glass relative grid h-20 grid-cols-[1fr_auto] items-center gap-4 px-3 sm:grid-cols-[1fr_minmax(0,2fr)_1fr] sm:px-4"
      >
        {/* Canción actual */}
        <div className="flex min-w-0 items-center gap-3">
          {track ? (
            <>
              <CoverArt track={track} className="size-12 shrink-0 rounded-md shadow-md shadow-fg/15" />
              <div className="min-w-0">
                <p className="truncate text-sm font-medium text-fg">{track.title}</p>
                <p className="truncate text-xs text-fg-muted">
                  {status === 'error' ? (
                    <span className="text-danger">{notice ?? 'Sin audio disponible'}</span>
                  ) : (
                    track.artist
                  )}
                </p>
              </div>
              <button
                type="button"
                onClick={() => onToggleLike(track)}
                aria-pressed={liked}
                aria-label={liked ? 'Quitar de favoritos' : 'Añadir a favoritos'}
                className={`ml-1 hidden shrink-0 rounded-full p-1.5 transition-colors sm:block ${
                  liked ? 'text-accent' : 'text-fg-muted hover:text-fg'
                }`}
              >
                <HeartIcon filled={liked} className="size-4.5" />
              </button>
            </>
          ) : (
            <p className="text-sm text-fg-muted">Elige una canción para empezar</p>
          )}
        </div>

        {/* Controles + progreso */}
        <div className="flex flex-col items-center gap-1.5">
          <div className="flex items-center gap-2 sm:gap-4">
            <button
              type="button"
              onClick={onPrev}
              disabled={!track}
              aria-label="Anterior"
              className="hidden rounded-full p-1.5 text-fg-soft transition-colors hover:text-fg disabled:opacity-40 sm:block"
            >
              <PrevIcon className="size-4.5" />
            </button>
            <button
              type="button"
              onClick={onTogglePlay}
              disabled={!track}
              aria-label={isPlaying ? 'Pausar' : 'Reproducir'}
              className="grid size-10 place-items-center rounded-full bg-accent text-on-accent transition-transform hover:scale-105 active:scale-95 disabled:opacity-40 disabled:hover:scale-100"
            >
              {status === 'loading' && isPlaying ? (
                <span className="size-4 animate-spin rounded-full border-2 border-on-accent/40 border-t-on-accent" />
              ) : isPlaying ? (
                <PauseIcon className="size-4.5" />
              ) : (
                <PlayIcon className="size-4.5" />
              )}
            </button>
            <button
              type="button"
              onClick={onNext}
              disabled={!track}
              aria-label="Siguiente"
              className="rounded-full p-1.5 text-fg-soft transition-colors hover:text-fg disabled:opacity-40"
            >
              <NextIcon className="size-4.5" />
            </button>
          </div>

          <div className="hidden w-full max-w-xl items-center gap-2 text-[11px] text-fg-muted tabular-nums sm:flex">
            <span className="w-9 text-right">{formatTime(position)}</span>
            <input
              type="range"
              min={0}
              max={duration || 1}
              step={500}
              value={Math.min(position, duration)}
              disabled={!track || status !== 'ready'}
              onChange={(e) => seek(Number(e.target.value))}
              aria-label="Posición de la canción"
              aria-valuetext={`${formatTime(position)} de ${formatTime(duration)}`}
              className="range"
              style={{ '--fill': `${progress}%` }}
            />
            <span className="w-9">{formatTime(duration)}</span>
          </div>
        </div>

        {/* Volumen + canción completa */}
        <div className="hidden items-center justify-end gap-2 sm:flex">
          {youtube && (
            <button
              type="button"
              onClick={() => set({ showVideo: !prefs.showVideo })}
              aria-pressed={!prefs.showVideo}
              aria-label={prefs.showVideo ? 'Ocultar vídeo' : 'Mostrar vídeo'}
              title={prefs.showVideo ? 'Ocultar vídeo' : 'Mostrar vídeo'}
              className={`rounded-full p-1.5 transition-colors ${
                prefs.showVideo ? 'text-fg-soft hover:text-fg' : 'bg-accent/10 text-accent'
              }`}
            >
              <EyeIcon off={!prefs.showVideo} className="size-4.5" />
            </button>
          )}
          <button
            type="button"
            onClick={onToggleLyrics}
            aria-pressed={lyricsOpen}
            aria-label={lyricsOpen ? 'Ocultar letras' : 'Mostrar letras'}
            title="Letras"
            className={`rounded-full p-1.5 transition-colors ${
              lyricsOpen ? 'bg-accent/10 text-accent' : 'text-fg-soft hover:text-fg'
            }`}
          >
            <LyricsIcon className="size-4.5" />
          </button>
          <button
            type="button"
            onClick={() => setVolume((v) => (v === 0 ? 70 : 0))}
            aria-label={volume === 0 ? 'Activar sonido' : 'Silenciar'}
            className="rounded-full p-1.5 text-fg-soft transition-colors hover:text-fg"
          >
            <VolumeIcon muted={volume === 0} className="size-4.5" />
          </button>
          <input
            type="range"
            min={0}
            max={100}
            value={volume}
            onChange={(e) => setVolume(Number(e.target.value))}
            aria-label="Volumen"
            className="range max-w-24"
            style={{ '--fill': `${volume}%` }}
          />
        </div>
      </footer>
    </div>
  )
}
