import { useEffect, useRef, useState } from 'react'
import { searchAlbums, searchTracks } from '../../lib/deezer'
import AlbumCard from '../album/AlbumCard'
import AsciiArt from '../ascii/AsciiArt'
import Fastfetch from '../ascii/Fastfetch'
import ASCII_2 from './ascii-2.txt?raw'
import { SearchIcon } from '../ui/Icons'
import Tabs from '../ui/Tabs'
import TrackRow from '../ui/TrackRow'

const FETCHERS = { tracks: searchTracks, albums: searchAlbums }

// Busca mientras escribes (con 300 ms de espera) y descarta respuestas viejas.
// Solo se consulta la pestaña visible.
function useSearch(query, kind) {
  const [state, setState] = useState({ key: '', results: [], error: null })
  const q = query.trim()
  const key = `${kind}:${q}`

  useEffect(() => {
    if (q.length < 2) return
    let cancelled = false
    const timer = setTimeout(() => {
      FETCHERS[kind](q)
        .then((results) => !cancelled && setState({ key, results, error: null }))
        .catch((err) => !cancelled && setState({ key, results: [], error: err.message }))
    }, 300)
    return () => {
      cancelled = true
      clearTimeout(timer)
    }
  }, [q, kind, key])

  const fresh = q.length >= 2 && state.key === key
  return {
    results: fresh ? state.results : [],
    error: fresh ? state.error : null,
    searching: q.length >= 2 && !fresh,
    active: q.length >= 2,
  }
}

const TABS = [
  { id: 'tracks', label: 'Canciones' },
  { id: 'albums', label: 'Álbumes' },
]

export default function SearchView({
  query,
  onQueryChange,
  kind,
  onKindChange,
  currentId,
  isPlaying,
  likedIds,
  onPlay,
  onToggleLike,
  onOpenAlbum,
  likesCount,
  albumsCount,
}) {
  const { results, error, searching, active } = useSearch(query, kind)
  const inputRef = useRef(null)

  useEffect(() => inputRef.current?.focus(), [])

  return (
    <main className="glass scroll-thin min-w-0 flex-1 overflow-y-auto px-3 py-6 sm:px-6">
      <header className="mb-6 px-2.5">
        <h1 className="text-3xl font-bold tracking-tight text-fg">Buscar</h1>
        <div className="relative mt-4 max-w-xl">
          <SearchIcon className="pointer-events-none absolute top-1/2 left-3.5 size-4.5 -translate-y-1/2 text-fg-muted" />
          <input
            ref={inputRef}
            type="search"
            value={query}
            onChange={(e) => onQueryChange(e.target.value)}
            placeholder={kind === 'albums' ? 'Álbum o artista…' : 'Canción, artista o álbum…'}
            aria-label="Buscar"
            className="w-full rounded-xl border border-line bg-surface py-3 pr-4 pl-10 text-sm text-fg placeholder:text-fg-muted focus:border-accent/50 focus:outline-none"
          />
        </div>
        <Tabs tabs={TABS} value={kind} onChange={onKindChange} className="mt-4" />
      </header>

      <div aria-live="polite">
        {!active && (
          <>
            <p className="px-2.5 text-sm text-fg-muted">Escribe al menos 2 letras para buscar.</p>
            {/* ASCII_2 (search/ascii-2.txt). */}
            <Fastfetch
              likesCount={likesCount}
              albumsCount={albumsCount}
              art={<AsciiArt text={ASCII_2} className="text-[10px]" />}
            />
          </>
        )}
        {searching && <p className="px-2.5 text-sm text-fg-muted">Buscando…</p>}
        {error && <p className="px-2.5 text-sm text-danger">{error}</p>}
        {active && !searching && !error && results.length === 0 && (
          <p className="px-2.5 text-sm text-fg-muted">Sin resultados para «{query.trim()}».</p>
        )}
      </div>

      {kind === 'tracks' && results.length > 0 && (
        <ol className="space-y-0.5">
          {results.map((track, i) => {
            const isActive = track.id === currentId
            return (
              <TrackRow
                key={track.id}
                track={track}
                index={i}
                queue={results}
                isActive={isActive}
                isPlaying={isActive && isPlaying}
                liked={likedIds.has(track.id)}
                onPlay={onPlay}
                onToggleLike={onToggleLike}
                onOpenAlbum={onOpenAlbum}
              />
            )
          })}
        </ol>
      )}

      {kind === 'albums' && results.length > 0 && (
        <ul className="grid grid-cols-[repeat(auto-fill,minmax(10rem,1fr))] gap-1">
          {results.map((album) => (
            <AlbumCard key={album.id} album={album} onOpen={onOpenAlbum} />
          ))}
        </ul>
      )}
    </main>
  )
}
