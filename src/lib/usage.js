// Contador del consumo de la cuota diaria de la YouTube Data API.
// Google la reinicia a medianoche hora del Pacífico; cada búsqueda cuesta 100
// unidades y cada consulta de detalles de vídeo, 1. Solo se cuentan las
// peticiones que salen de esta app: lo que sale de la caché no gasta nada.
import { useSyncExternalStore } from 'react'
import { read, write } from './storage'

export const YOUTUBE_DAILY_LIMIT = 10_000
export const UNITS = { search: 100, videos: 1 }

const PACIFIC = 'America/Los_Angeles'

// Fecha "del día de cuota" (YYYY-MM-DD en hora del Pacífico).
const quotaDay = (date = new Date()) => new Intl.DateTimeFormat('en-CA', { timeZone: PACIFIC }).format(date)

// Próxima medianoche del Pacífico, como fecha local.
function nextReset(now = new Date()) {
  const parts = Object.fromEntries(
    new Intl.DateTimeFormat('en-US', { timeZone: PACIFIC, hour: 'numeric', minute: 'numeric', hourCycle: 'h23' })
      .formatToParts(now)
      .map((p) => [p.type, Number(p.value)]),
  )
  const minutesLeft = 24 * 60 - (parts.hour * 60 + parts.minute)
  return new Date(now.getTime() + minutesLeft * 60_000)
}

const listeners = new Set()
let snapshot = null

function compute() {
  const saved = read('usage:youtube')
  const used = saved?.day === quotaDay() ? saved.units : 0
  return { used, limit: YOUTUBE_DAILY_LIMIT, resetAt: nextReset() }
}

export function recordYoutubeUnits(units) {
  const day = quotaDay()
  const saved = read('usage:youtube')
  const prev = saved?.day === day ? saved.units : 0
  write('usage:youtube', { day, units: prev + units })
  snapshot = compute()
  for (const l of listeners) l()
}

function subscribe(listener) {
  listeners.add(listener)
  return () => listeners.delete(listener)
}

export function useYoutubeUsage() {
  return useSyncExternalStore(subscribe, () => (snapshot ??= compute()))
}

// Espacio que ocupa Menta en localStorage (texto UTF-16: 2 bytes por carácter).
// WebKit permite unos 5 MB por origen.
export const STORAGE_LIMIT_BYTES = 5 * 1024 * 1024

export function localStorageBytes() {
  try {
    let chars = 0
    for (let i = 0; i < localStorage.length; i++) {
      const k = localStorage.key(i)
      if (k?.startsWith('menta:')) chars += k.length + (localStorage.getItem(k)?.length ?? 0)
    }
    return chars * 2
  } catch {
    return 0
  }
}
