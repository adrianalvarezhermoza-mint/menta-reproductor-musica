import { getApiKey } from './apiKeys'
import { createQueue, sleep } from './queue'

const API_KEY = getApiKey('lastfm')
const API = 'https://ws.audioscrobbler.com/2.0/'
// Last.fm pide no superar ~5 peticiones por segundo.
const enqueue = createQueue({ concurrency: 4, minIntervalMs: 220 })

export const isLastfmConfigured = Boolean(API_KEY)

async function call(method, params, retries = 2) {
  const url = new URL(API)
  url.search = new URLSearchParams({ method, api_key: API_KEY, format: 'json', autocorrect: '1', ...params })
  // Sin respuesta en 15 s (conexión caída o lenta): error claro en vez de
  // dejar las listas "cargando" para siempre.
  const res = await fetch(url, { signal: AbortSignal.timeout(15_000) }).catch((err) => {
    throw new Error(err.name === 'TimeoutError' ? 'Last.fm no responde: revisa tu conexión.' : 'Sin conexión con Last.fm.')
  })
  const data = await res.json().catch(() => null)

  // Código 29 = límite de peticiones superado.
  if ((res.status === 429 || data?.error === 29) && retries > 0) {
    await sleep(1500)
    return call(method, params, retries - 1)
  }
  // Código 6 = artista/canción/etiqueta no encontrada: no es un fallo real.
  if (data?.error === 6) return null
  if (!res.ok || data?.error) throw new Error(`Last.fm: ${data?.message ?? res.status}`)
  return data
}

const lfm = (method, params) => enqueue(() => call(method, params))

// Last.fm devuelve un objeto suelto en vez de un array cuando hay un solo resultado.
const list = (x) => (Array.isArray(x) ? x : x ? [x] : [])

const toTrack = (t) => ({
  title: t.name,
  artist: typeof t.artist === 'string' ? t.artist : t.artist?.name,
  listeners: Number(t.listeners) || null,
})

export async function getSimilarArtists(artist, limit = 30) {
  const data = await lfm('artist.getSimilar', { artist, limit })
  return list(data?.similarartists?.artist).map((a) => ({ name: a.name, match: Number(a.match) }))
}

export async function getArtistTopTracks(artist, limit = 5) {
  const data = await lfm('artist.getTopTracks', { artist, limit })
  return list(data?.toptracks?.track).map(toTrack)
}

export async function getArtistListeners(artist) {
  const data = await lfm('artist.getInfo', { artist })
  return Number(data?.artist?.stats?.listeners) || null
}

export async function getArtistTags(artist, limit = 5) {
  const data = await lfm('artist.getTopTags', { artist })
  return list(data?.toptags?.tag)
    .slice(0, limit)
    .map((t) => t.name.toLowerCase())
}

export async function getTrackTags(artist, track, limit = 8) {
  const data = await lfm('track.getTopTags', { artist, track })
  return list(data?.toptags?.tag)
    .slice(0, limit)
    .map((t) => ({ name: t.name.toLowerCase(), count: Number(t.count) || 0 }))
}

// Datos de un usuario de Last.fm: no requieren su contraseña, solo que su
// perfil sea público (lo es por defecto).
export async function getUserTopArtists(user, { period = '1month', limit = 20 } = {}) {
  const data = await lfm('user.getTopArtists', { user, period, limit })
  if (!data) throw new Error(`No existe el usuario de Last.fm "${user}".`)
  return list(data.topartists?.artist).map((a) => a.name)
}

export async function getUserRecentTracks(user, limit = 20) {
  const data = await lfm('user.getRecentTracks', { user, limit })
  return list(data?.recenttracks?.track).map((t) => ({ title: t.name, artist: t.artist?.['#text'] ?? t.artist?.name }))
}

export async function getTagTopTracks(tag, { limit = 50, page = 1 } = {}) {
  const data = await lfm('tag.getTopTracks', { tag, limit, page })
  return list(data?.tracks?.track).map(toTrack)
}
