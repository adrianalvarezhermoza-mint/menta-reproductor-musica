import { useEffect, useState } from 'react'
import { searchArtists } from '../../lib/deezer'
import { SearchIcon } from '../ui/Icons'
import UsageMeter from './UsageMeter'

const MIN_ARTISTS = 3

function useArtistSearch(query) {
  const [state, setState] = useState({ query: '', results: [], error: null })
  const q = query.trim()

  useEffect(() => {
    if (q.length < 2) return
    let cancelled = false
    // Espera a que dejes de escribir para no lanzar una búsqueda por tecla.
    const timer = setTimeout(() => {
      searchArtists(q)
        .then((results) => !cancelled && setState({ query: q, results, error: null }))
        .catch((err) => !cancelled && setState({ query: q, results: [], error: err.message }))
    }, 350)
    return () => {
      cancelled = true
      clearTimeout(timer)
    }
  }, [q])

  const fresh = q.length >= 2 && state.query === q
  return { results: fresh ? state.results : [], error: fresh ? state.error : null, searching: q.length >= 2 && !fresh }
}

export default function OnboardingView({ initial, onSave, onCancel }) {
  const [artists, setArtists] = useState(initial.artists)
  const [lastfmUser, setLastfmUser] = useState(initial.lastfmUser)
  const [query, setQuery] = useState('')
  const { results, error, searching } = useArtistSearch(query)

  const chosen = new Set(artists.map((a) => a.toLowerCase()))
  const add = (name) => {
    if (!chosen.has(name.toLowerCase())) setArtists((a) => [...a, name])
    setQuery('')
  }
  const removeArtist = (name) => setArtists((a) => a.filter((x) => x !== name))
  const user = lastfmUser.trim()
  const ready = artists.length >= MIN_ARTISTS || user.length > 0

  return (
    <main className="glass scroll-thin min-w-0 flex-1 overflow-y-auto px-5 py-8 sm:px-10">
      <div className="mx-auto max-w-2xl">
        <p className="text-sm font-medium text-accent">Tus gustos</p>
        <h1 className="mt-1 text-3xl font-bold tracking-tight text-fg">¿Qué estás escuchando últimamente?</h1>
        <p className="mt-2 text-sm leading-relaxed text-fg-soft">
          Elige al menos {MIN_ARTISTS} artistas. Los primeros 3 serán tus favoritos para el Radar de Afinidad. Nunca te
          recomendaremos canciones suyas.
        </p>

        <div className="relative mt-6">
          <SearchIcon className="pointer-events-none absolute top-1/2 left-3.5 size-4.5 -translate-y-1/2 text-fg-muted" />
          <input
            type="search"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            onKeyDown={(e) => e.key === 'Enter' && results[0] && add(results[0].name)}
            placeholder="Busca un artista…"
            aria-label="Buscar artista"
            className="w-full rounded-xl border border-line bg-surface py-3 pr-4 pl-10 text-sm text-fg placeholder:text-fg-muted focus:border-accent/50 focus:outline-none"
          />
        </div>

        {(results.length > 0 || searching || error) && (
          <ul className="mt-2 grid grid-cols-2 gap-1 sm:grid-cols-4" aria-live="polite">
            {searching && <li className="col-span-full px-2 py-3 text-sm text-fg-muted">Buscando…</li>}
            {error && <li className="col-span-full px-2 py-3 text-sm text-danger">{error}</li>}
            {results.map((a) => (
              <li key={a.id}>
                <button
                  type="button"
                  onClick={() => add(a.name)}
                  disabled={chosen.has(a.name.toLowerCase())}
                  className="flex w-full items-center gap-2.5 rounded-xl p-2 text-left transition-colors hover:bg-fg/[0.05] disabled:opacity-40"
                >
                  <img src={a.picture} alt="" loading="lazy" className="size-10 shrink-0 rounded-full bg-accent-wash object-cover" />
                  <span className="truncate text-sm text-fg">{a.name}</span>
                </button>
              </li>
            ))}
          </ul>
        )}

        <ol className="mt-6 flex flex-wrap gap-2" aria-label="Artistas elegidos">
          {artists.map((name, i) => (
            <li key={name}>
              <button
                type="button"
                onClick={() => removeArtist(name)}
                aria-label={`Quitar ${name}`}
                className={`flex items-center gap-2 rounded-full border px-3.5 py-1.5 text-sm transition-colors hover:border-rose-500/40 hover:text-danger ${
                  i < 3 ? 'border-accent/40 bg-accent/10 text-fg' : 'border-line text-fg-soft'
                }`}
              >
                {name}
                <span aria-hidden="true" className="text-xs opacity-60">
                  ✕
                </span>
              </button>
            </li>
          ))}
          {artists.length === 0 && <li className="text-sm text-fg-muted">Aún no has elegido ningún artista.</li>}
        </ol>

        <details className="mt-8 rounded-xl border border-line p-4" open={Boolean(initial.lastfmUser)}>
          <summary className="cursor-pointer text-sm font-medium text-fg">¿Usas Last.fm? Importa tu historial</summary>
          <p className="mt-2 text-sm leading-relaxed text-fg-muted">
            Si registras lo que escuchas en Last.fm (Spotify gratis también puede hacerlo desde su configuración), tus
            recomendaciones se ajustarán solas. Solo hace falta tu nombre de usuario.
          </p>
          <input
            type="text"
            value={lastfmUser}
            onChange={(e) => setLastfmUser(e.target.value)}
            placeholder="Usuario de Last.fm"
            aria-label="Usuario de Last.fm"
            autoComplete="off"
            className="mt-3 w-full rounded-lg border border-line bg-surface px-3 py-2 text-sm text-fg placeholder:text-fg-muted focus:border-accent/50 focus:outline-none sm:max-w-xs"
          />
        </details>

        <UsageMeter />

        <div className="mt-8 flex items-center gap-3">
          <button
            type="button"
            onClick={() => onSave({ artists, lastfmUser: user })}
            disabled={!ready}
            className="rounded-full bg-accent px-6 py-2.5 text-sm font-semibold text-on-accent transition-transform hover:scale-[1.03] active:scale-[0.98] disabled:opacity-40 disabled:hover:scale-100"
          >
            Ver mis recomendaciones
          </button>
          {onCancel && (
            <button type="button" onClick={onCancel} className="px-3 py-2 text-sm text-fg-muted hover:text-fg">
              Cancelar
            </button>
          )}
          {!ready && (
            <span className="text-xs text-fg-muted">
              Faltan {MIN_ARTISTS - artists.length} artista{MIN_ARTISTS - artists.length === 1 ? '' : 's'}
            </span>
          )}
        </div>
      </div>
    </main>
  )
}
