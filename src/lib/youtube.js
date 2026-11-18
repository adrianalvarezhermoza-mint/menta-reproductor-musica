// Búsqueda con la YouTube Data API (clave gratuita, ~100 búsquedas/día) y
// carga perezosa del IFrame Player API oficial: el script de YouTube solo se
// descarga la primera vez que reproduces algo.
import { getApiKey } from './apiKeys'
import { cached } from './storage'
import { recordYoutubeUnits, UNITS } from './usage'

const API_KEY = getApiKey('youtube')
const SEARCH_URL = 'https://www.googleapis.com/youtube/v3/search'
const DAY = 24 * 3_600_000

export const isYoutubeConfigured = Boolean(API_KEY)

export class QuotaError extends Error {}

const simplify = (s) =>
  s
    .toLowerCase()
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .replace(/[^a-z0-9]+/g, ' ')
    .trim()

// Versiones que casi nunca son lo que buscas (salvo que el título lo pida).
const UNWANTED = ['live', 'en vivo', 'cover', 'karaoke', 'remix', 'sped up', 'slowed', '8d', 'reaction', 'instrumental', 'tutorial']

// Prioriza los canales "Artista - Topic" (audio oficial subido por la
// discográfica), luego "official audio", y penaliza directos, covers, etc.
function score(item, title, artist) {
  const videoTitle = simplify(item.snippet.title)
  const channel = simplify(item.snippet.channelTitle)
  const wantedTitle = simplify(title)
  const wantedArtist = simplify(artist)
  let s = 0
  if (channel === `${wantedArtist} topic`) s += 5
  else if (channel.includes(wantedArtist)) s += 2
  if (videoTitle.includes(wantedTitle)) s += 2
  if (/official audio|audio oficial/.test(videoTitle)) s += 2
  else if (/official (music )?video|video oficial/.test(videoTitle)) s += 1
  for (const w of UNWANTED) if (videoTitle.includes(w) && !wantedTitle.includes(w)) s -= 3
  return s
}

async function search(title, artist) {
  const url = new URL(SEARCH_URL)
  url.search = new URLSearchParams({
    key: API_KEY,
    part: 'snippet',
    type: 'video',
    videoCategoryId: '10', // Música
    videoEmbeddable: 'true',
    videoSyndicated: 'true', // reproducible fuera de youtube.com
    maxResults: '6',
    q: `${artist} ${title}`,
    fields: 'items(id/videoId,snippet(title,channelTitle))',
  })
  recordYoutubeUnits(UNITS.search)
  const res = await fetch(url)
  const data = await res.json().catch(() => null)
  if (!res.ok) {
    const reason = data?.error?.errors?.[0]?.reason
    if (reason === 'quotaExceeded' || reason === 'dailyLimitExceeded') {
      throw new QuotaError('Se agotaron las búsquedas de YouTube de hoy.')
    }
    if (reason === 'keyInvalid' || res.status === 400) throw new Error('La API key de YouTube no es válida.')
    throw new Error(`YouTube respondió ${res.status}`)
  }
  return (data.items ?? [])
    .map((item) => ({ id: item.id.videoId, score: score(item, title, artist) }))
    .filter((v) => v.id && v.score > -2)
    .sort((a, b) => b.score - a.score)
    .slice(0, 3)
    .map((v) => v.id)
}

// Hasta 3 vídeos candidatos, del mejor al peor. Se cachean 90 días: cada
// búsqueda gasta 100 de las 10 000 unidades diarias gratuitas.
export function findVideos(title, artist) {
  const key = `${simplify(artist)}|${simplify(title)}`
  return cached(`yt:${key}`, 90 * DAY, () => search(title, artist), (ids) => ids.length > 0)
}

// --- Mixtapes largas (NTS Channels) ---------------------------------------

const VIDEOS_URL = 'https://www.googleapis.com/youtube/v3/videos'
const HOUR = 3_600_000

// "PT3H12M5S" → milisegundos.
function isoDurationMs(iso) {
  const [, h = 0, m = 0, s = 0] = iso.match(/PT(?:(\d+)H)?(?:(\d+)M)?(?:(\d+)S)?/) ?? []
  return (Number(h) * 3600 + Number(m) * 60 + Number(s)) * 1000
}

async function apiGet(url, params) {
  const u = new URL(url)
  u.search = new URLSearchParams({ key: API_KEY, ...params })
  recordYoutubeUnits(url === SEARCH_URL ? UNITS.search : UNITS.videos)
  const res = await fetch(u)
  const data = await res.json().catch(() => null)
  if (!res.ok) {
    const reason = data?.error?.errors?.[0]?.reason
    if (reason === 'quotaExceeded' || reason === 'dailyLimitExceeded') {
      throw new QuotaError('Se agotaron las búsquedas de YouTube de hoy.')
    }
    throw new Error(`YouTube respondió ${res.status}`)
  }
  return data
}

// Busca mezclas largas reales y comprueba su duración: se quedan las de 2 a
// 5 horas (si hay menos de 3, se aceptan desde 1 hora). Coste: 101 unidades
// de cuota por búsqueda; el resultado se guarda 7 días por estación.
async function searchMixes(query) {
  const found = await apiGet(SEARCH_URL, {
    part: 'id',
    type: 'video',
    videoDuration: 'long', // > 20 min (filtro de YouTube)
    videoEmbeddable: 'true',
    videoSyndicated: 'true',
    maxResults: '15',
    q: query,
    fields: 'items(id/videoId)',
  })
  const ids = (found.items ?? []).map((i) => i.id.videoId).filter(Boolean)
  if (ids.length === 0) return []
  const details = await apiGet(VIDEOS_URL, {
    part: 'contentDetails,snippet',
    id: ids.join(','),
    fields: 'items(id,contentDetails/duration,snippet(title,channelTitle))',
  })
  const videos = (details.items ?? []).map((v) => ({
    videoId: v.id,
    title: v.snippet.title,
    channel: v.snippet.channelTitle,
    durationMs: isoDurationMs(v.contentDetails.duration),
  }))
  const ideal = videos.filter((v) => v.durationMs >= 2 * HOUR && v.durationMs <= 5 * HOUR)
  return (ideal.length >= 3 ? ideal : videos.filter((v) => v.durationMs >= HOUR)).slice(0, 4)
}

export function findMixes(stationId, query) {
  return cached(`yt:mix:${stationId}`, 7 * DAY, () => searchMixes(query), (list) => list.length >= 3)
}

let apiPromise = null

export function loadIframeApi() {
  apiPromise ??= new Promise((resolve, reject) => {
    if (window.YT?.Player) {
      resolve(window.YT)
      return
    }
    const previous = window.onYouTubeIframeAPIReady
    window.onYouTubeIframeAPIReady = () => {
      previous?.()
      resolve(window.YT)
    }
    const script = document.createElement('script')
    script.src = 'https://www.youtube.com/iframe_api'
    script.async = true
    script.onerror = () => {
      apiPromise = null
      reject(new Error('No se pudo cargar el reproductor de YouTube'))
    }
    document.head.append(script)
  })
  return apiPromise
}
