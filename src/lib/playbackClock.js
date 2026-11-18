import { useSyncExternalStore } from 'react'

// Posición de reproducción compartida fuera del árbol de React: el reproductor
// la publica y solo los componentes suscritos (barra y letras) se repintan,
// no la app entera, varias veces por segundo.
let state = { trackId: null, position: 0, duration: 0 }
let seeker = () => {}
const listeners = new Set()

export const playbackClock = {
  publish(next) {
    state = next
    for (const l of listeners) l()
  },
  setSeeker(fn) {
    seeker = fn
  },
  seek(ms) {
    seeker(ms)
  },
}

function subscribe(listener) {
  listeners.add(listener)
  return () => listeners.delete(listener)
}

export function usePlaybackClock() {
  return useSyncExternalStore(subscribe, () => state)
}
