// Pequeñas utilidades de presentación compartidas por varios componentes.

export function formatLength(ms) {
  if (!ms) return ''
  const s = Math.round(ms / 1000)
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`
}

const ALBUM_TYPES = { album: 'Álbum', ep: 'EP', single: 'Sencillo', compile: 'Recopilatorio' }

export const albumTypeLabel = (type) => ALBUM_TYPES[type] ?? 'Álbum'

// Canción al azar de una lista, evitando repetir la que ya suena.
export function pickRandom(tracks, currentId) {
  const pool = tracks.length > 1 ? tracks.filter((t) => t.id !== currentId) : tracks
  return pool[Math.floor(Math.random() * pool.length)]
}
