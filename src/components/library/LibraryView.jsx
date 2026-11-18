import { useMemo, useState } from 'react'
import AlbumCard from '../album/AlbumCard'
import AsciiArt from '../ascii/AsciiArt'
import ASCII_3 from './ascii-3.txt?raw'
import ASCII_4 from './ascii-4.txt?raw'
import { HeartIcon, PlayIcon } from '../ui/Icons'
import Tabs from '../ui/Tabs'
import TrackRow from '../ui/TrackRow'

const SORTS = {
  recent: { label: 'Recientes', fn: (a, b) => (b.addedAt ?? 0) - (a.addedAt ?? 0) },
  title: { label: 'Título', fn: (a, b) => a.title.localeCompare(b.title, 'es') },
  artist: { label: 'Artista', fn: (a, b) => a.artist.localeCompare(b.artist, 'es') },
}

function useFiltered(items, filter, sort, fields) {
  return useMemo(() => {
    const f = filter.trim().toLowerCase()
    const list = f ? items.filter((it) => fields.map((k) => it[k] ?? '').join(' ').toLowerCase().includes(f)) : items
    return [...list].sort(SORTS[sort].fn)
  }, [items, filter, sort, fields])
}

const TRACK_FIELDS = ['title', 'artist', 'album']
const ALBUM_FIELDS = ['title', 'artist']

export default function LibraryView({ likes, albums, currentId, isPlaying, onPlay, onToggleLike, onOpenAlbum }) {
  const [tab, setTab] = useState('tracks')
  const [sort, setSort] = useState('recent')
  const [filter, setFilter] = useState('')
  const tracks = useFiltered(likes, filter, sort, TRACK_FIELDS)
  const savedAlbums = useFiltered(albums, filter, sort, ALBUM_FIELDS)
  const isTracks = tab === 'tracks'
  const empty = isTracks ? likes.length === 0 : albums.length === 0
  // Arte fijo de cada pestaña: ASCII_3 en Canciones (library/ascii-3.txt) y
  // ASCII_4 en Álbumes (library/ascii-4.txt). Si hay contenido, va debajo.
  const art = isTracks ? ASCII_3 : ASCII_4

  return (
    <main className="glass scroll-thin min-w-0 flex-1 overflow-y-auto px-3 py-6 sm:px-6">
      <header className="mb-5 flex flex-wrap items-end justify-between gap-4 px-2.5">
        <div>
          <p className="text-sm font-medium text-accent">Tu Biblioteca</p>
          <h1 className="mt-1 text-3xl font-bold tracking-tight text-fg">Favoritos</h1>
          <p className="mt-1 text-sm text-fg-muted">Guardado solo en este equipo, sin cuentas.</p>
        </div>
        {isTracks && likes.length > 0 && (
          <button
            type="button"
            onClick={() => onPlay(tracks[0], tracks)}
            disabled={tracks.length === 0}
            className="flex items-center gap-2 rounded-full bg-accent px-5 py-2.5 text-sm font-semibold text-on-accent transition-transform hover:scale-[1.03] active:scale-[0.98] disabled:opacity-40"
          >
            <PlayIcon className="size-4" />
            Reproducir
          </button>
        )}
      </header>

      <Tabs
        className="mb-4 px-2.5"
        value={tab}
        onChange={setTab}
        tabs={[
          { id: 'tracks', label: 'Canciones', count: likes.length },
          { id: 'albums', label: 'Álbumes', count: albums.length },
        ]}
      />

      {empty ? (
        <div className="mx-2.5 mt-8 flex flex-wrap items-center gap-8">
          <AsciiArt text={art} className="text-[10px]" />
          <div className="max-w-xs text-sm leading-relaxed text-fg-muted">
            <HeartIcon className="mb-3 size-8 text-accent" />
            {isTracks
              ? 'Aún no has guardado canciones. Pulsa el corazón en el reproductor o en cualquier lista y aparecerán aquí.'
              : 'Aún no has guardado álbumes. Búscalos en Buscar → Álbumes, ábrelos y pulsa «Guardar».'}
          </div>
        </div>
      ) : (
        <>
          <div className="mb-3 flex flex-wrap items-center gap-2 px-2.5">
            <input
              type="search"
              value={filter}
              onChange={(e) => setFilter(e.target.value)}
              placeholder="Filtrar…"
              aria-label="Filtrar la Biblioteca"
              className="w-48 rounded-lg border border-line bg-surface px-3 py-1.5 text-sm text-fg placeholder:text-fg-muted focus:border-accent/50 focus:outline-none"
            />
            <div role="group" aria-label="Ordenar por" className="flex gap-1">
              {Object.entries(SORTS).map(([id, { label }]) => (
                <button
                  key={id}
                  type="button"
                  onClick={() => setSort(id)}
                  aria-pressed={sort === id}
                  className={`rounded-full px-3 py-1 text-xs font-medium transition-colors ${
                    sort === id ? 'bg-accent/15 text-accent' : 'text-fg-muted hover:bg-fg/[0.05] hover:text-fg'
                  }`}
                >
                  {label}
                </button>
              ))}
            </div>
          </div>

          {isTracks ? (
            <ol className="space-y-0.5">
              {tracks.map((track, i) => {
                const isActive = track.id === currentId
                return (
                  <TrackRow
                    key={track.id}
                    track={track}
                    index={i}
                    queue={tracks}
                    isActive={isActive}
                    isPlaying={isActive && isPlaying}
                    liked
                    onPlay={onPlay}
                    onToggleLike={onToggleLike}
                    onOpenAlbum={onOpenAlbum}
                  />
                )
              })}
            </ol>
          ) : (
            <ul className="grid grid-cols-[repeat(auto-fill,minmax(10rem,1fr))] gap-1">
              {savedAlbums.map((album) => (
                <AlbumCard key={album.id} album={album} onOpen={onOpenAlbum} />
              ))}
            </ul>
          )}
          <div className="mt-10 flex justify-center pb-4">
            <AsciiArt text={art} className="text-[10px]" />
          </div>
        </>
      )}
    </main>
  )
}
