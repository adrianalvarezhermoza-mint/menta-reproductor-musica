// Claves de API (Last.fm y YouTube). Cada persona usa las suyas: se pegan en
// la propia app (panel "Claves de API") y se guardan solo en este equipo.
//
// En desarrollo (`npm run dev`) también se leen de `.env.local` como atajo.
// Al compilar, `import.meta.env.DEV` vale `false` y Vite elimina esa rama,
// así que tus claves de `.env.local` nunca acaban dentro del `.deb`.
import { read, write } from './storage'

const STORAGE_KEY = 'apiKeys'

const DEV_KEYS = import.meta.env.DEV
  ? { lastfm: import.meta.env.VITE_LASTFM_API_KEY ?? '', youtube: import.meta.env.VITE_YOUTUBE_API_KEY ?? '' }
  : { lastfm: '', youtube: '' }

export function getSavedKeys() {
  const saved = read(STORAGE_KEY) ?? {}
  return { lastfm: saved.lastfm ?? '', youtube: saved.youtube ?? '' }
}

// Clave en uso: la guardada en la app y, si no hay, la de `.env.local` (solo en desarrollo).
export function getApiKey(name) {
  return getSavedKeys()[name] || DEV_KEYS[name] || ''
}

export const hasDevKey = (name) => Boolean(DEV_KEYS[name])

// Guarda las claves y recarga la app para que todo arranque con ellas.
export function saveKeys({ lastfm, youtube }) {
  write(STORAGE_KEY, { lastfm: lastfm.trim(), youtube: youtube.trim() })
  window.location.reload()
}
