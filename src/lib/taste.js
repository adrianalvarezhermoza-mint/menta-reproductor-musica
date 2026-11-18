// Tus gustos viven en este navegador: artistas elegidos, usuario de Last.fm
// opcional, historial de reproducción y "me gusta". Nada sale de tu equipo
// salvo los nombres que se consultan a Last.fm y Deezer.
import { read, write } from './storage'

const KEY = 'taste'
const HISTORY_MAX = 30

const empty = { artists: [], lastfmUser: '', history: [], likes: [], albums: [] }

// Los "me gusta" antiguos solo guardaban título y artista; el id ("dz-123")
// basta para recuperar el de Deezer y poder reproducirlos.
function migrateLike(like) {
  if (like.deezerId || !like.id?.startsWith('dz-')) return like
  return { ...like, deezerId: Number(like.id.slice(3)), durationMs: 30_000 }
}

export function loadTaste() {
  const taste = { ...empty, ...read(KEY) }
  return { ...taste, likes: taste.likes.map(migrateLike) }
}

export function saveTaste(taste) {
  write(KEY, taste)
}

export function hasTaste(taste) {
  return taste.artists.length >= 3 || Boolean(taste.lastfmUser)
}

// Solo se guarda lo que necesita el motor (título y artista), no la canción entera.
export function withPlay(taste, track) {
  const entry = { title: track.title, artist: track.artist }
  const history = [entry, ...taste.history.filter((h) => h.title !== entry.title || h.artist !== entry.artist)]
  return { ...taste, history: history.slice(0, HISTORY_MAX) }
}

// La Biblioteca guarda lo justo para volver a reproducir la canción sin
// buscarla otra vez (unos 300 bytes por canción en localStorage).
export function withLikeToggled(taste, track) {
  const liked = taste.likes.some((l) => l.id === track.id)
  if (liked) return { ...taste, likes: taste.likes.filter((l) => l.id !== track.id) }
  const { id, deezerId, youtubeOnly, youtubeId, mix, title, artist, album, albumId, cover, durationMs, lengthMs, link, palette } =
    track
  const entry = {
    id,
    deezerId,
    youtubeOnly,
    youtubeId,
    mix,
    title,
    artist,
    album,
    albumId,
    cover,
    durationMs,
    lengthMs,
    link,
    palette,
    addedAt: Date.now(),
  }
  return { ...taste, likes: [entry, ...taste.likes] }
}

// Álbumes guardados: solo la ficha; las canciones se piden al abrirlo.
export function withAlbumToggled(taste, album) {
  const saved = taste.albums.some((a) => a.id === album.id)
  if (saved) return { ...taste, albums: taste.albums.filter((a) => a.id !== album.id) }
  const { id, deezerAlbumId, title, artist, cover, year, trackCount, type, link } = album
  return {
    ...taste,
    albums: [{ id, deezerAlbumId, title, artist, cover, year, trackCount, type, link, addedAt: Date.now() }, ...taste.albums],
  }
}
