// Letras desde LRCLIB (https://lrclib.net): base de datos pública y gratuita,
// sin clave, con letras sincronizadas en formato LRC cuando existen.
import { sleep } from './queue'
import { cached } from './storage'

const API = 'https://lrclib.net/api/search'
const DAY = 24 * 3_600_000

const simplify = (s) =>
  s
    .toLowerCase()
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .replace(/\(.*?\)|\[.*?\]|-.*remaster.*$|remasterizado.*$/g, '')
    .replace(/[^a-z0-9]+/g, ' ')
    .trim()

async function request(params, retries = 2) {
  const res = await fetch(`${API}?${new URLSearchParams(params)}`)
  // LRCLIB responde 503 cuando está saturado: se reintenta con espera.
  if (res.status === 503 && retries > 0) {
    await sleep(1500 * (3 - retries))
    return request(params, retries - 1)
  }
  if (!res.ok) throw new Error(`El servicio de letras respondió ${res.status}`)
  return res.json()
}

async function search(title, artist) {
  let results = await request({ artist_name: artist, track_name: title })
  if (results.length === 0) results = await request({ q: `${artist} ${title}` })
  const wanted = simplify(artist)
  // Solo se guardan los 3 mejores candidatos del artista correcto, para no
  // llenar localStorage con versiones repetidas.
  return results
    .filter((r) => simplify(r.artistName).includes(wanted) || wanted.includes(simplify(r.artistName)))
    .sort((a, b) => Number(Boolean(b.syncedLyrics)) - Number(Boolean(a.syncedLyrics)))
    .slice(0, 3)
    .map((r) => ({
      durationMs: Math.round((r.duration || 0) * 1000),
      synced: r.syncedLyrics || null,
      plain: r.plainLyrics || null,
      instrumental: Boolean(r.instrumental),
    }))
}

export function findLyrics(title, artist) {
  return cached(`lyrics:${simplify(artist)}|${simplify(title)}`, 30 * DAY, () => search(title, artist), (r) => r.length > 0)
}

// Elige la versión cuya duración se parece más a la que suena (los vídeos
// pueden durar algo distinto), prefiriendo las sincronizadas.
export function pickLyrics(candidates, durationMs) {
  if (!candidates?.length) return null
  const cost = (c) => (c.synced ? 0 : 20_000) + (durationMs && c.durationMs ? Math.abs(c.durationMs - durationMs) : 0)
  return [...candidates].sort((a, b) => cost(a) - cost(b))[0]
}

// "[01:23.45] texto" → { time: 83450, text }
export function parseLrc(lrc) {
  const lines = []
  for (const raw of lrc.split('\n')) {
    const stamps = [...raw.matchAll(/\[(\d+):(\d+(?:\.\d+)?)\]/g)]
    if (stamps.length === 0) continue
    const text = raw.replace(/\[[^\]]*\]/g, '').trim()
    for (const [, m, s] of stamps) lines.push({ time: Number(m) * 60_000 + Number(s) * 1000, text })
  }
  return lines.sort((a, b) => a.time - b.time)
}

// Índice de la última línea cuyo tiempo ya pasó (búsqueda binaria).
export function activeLineIndex(lines, positionMs) {
  let lo = 0
  let hi = lines.length - 1
  let found = -1
  while (lo <= hi) {
    const mid = (lo + hi) >> 1
    if (lines[mid].time <= positionMs) {
      found = mid
      lo = mid + 1
    } else {
      hi = mid - 1
    }
  }
  return found
}
