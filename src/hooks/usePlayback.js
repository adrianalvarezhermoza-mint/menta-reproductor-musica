import { useEffect, useRef, useState } from 'react'
import { playbackClock } from '../lib/playbackClock'
import { isPlayable } from '../lib/recommendations'
import { findVideos, isYoutubeConfigured, loadIframeApi, QuotaError } from '../lib/youtube'

// El mínimo que exige YouTube (200×200). Con un viewport tan pequeño YouTube
// sirve resoluciones bajas, lo que reduce memoria y decodificación de vídeo.
export const DOCK_WIDTH = 208
export const DOCK_HEIGHT = 200

// Motor imperativo fuera de React: un único reproductor de YouTube reutilizado
// toda la sesión (cambiar de canción no crea iframes). TODO el audio sale de
// YouTube y completo; Deezer solo aporta metadatos y carátulas.
// `ui` contiene los setters de estado y refs con los valores más recientes.
const MAX_SKIPS = 5 // tras 5 canciones seguidas sin vídeo, se para en vez de saltar sin fin

function createEngine(ui) {
  let player = null
  let playerPromise = null
  let active = false // hay un vídeo cargado para la canción actual
  let token = 0 // invalida trabajo asíncrono de canciones anteriores
  let candidates = []
  let poll = null
  let skips = 0

  const latest = () => ui.latest.current

  function getPlayer() {
    playerPromise ??= loadIframeApi().then(
      (YT) =>
        new Promise((resolve) => {
          const el = document.createElement('div')
          ui.dock.current.append(el)
          const p = new YT.Player(el, {
            width: DOCK_WIDTH,
            height: DOCK_HEIGHT,
            host: 'https://www.youtube-nocookie.com',
            playerVars: { controls: 0, disablekb: 1, fs: 0, iv_load_policy: 3, playsinline: 1, rel: 0, origin: location.origin },
            events: {
              onReady: () => {
                player = p
                p.setVolume(latest().volume)
                resolve(p)
              },
              onStateChange: (e) => onYoutubeState(e.data),
              onError: () => active && playNextCandidate(token),
            },
          })
        }),
    )
    return playerPromise
  }

  function startPoll() {
    stopPoll()
    poll = setInterval(() => ui.setPosition(player.getCurrentTime() * 1000), 500)
  }

  function stopPoll() {
    clearInterval(poll)
    poll = null
  }

  function stopAll() {
    stopPoll()
    active = false
    // stopVideo libera el búfer del vídeo anterior.
    player?.stopVideo()
  }

  function onYoutubeState(state) {
    if (!active) return
    const S = window.YT.PlayerState
    if (state === S.PLAYING) {
      skips = 0
      ui.setStatus('ready')
      ui.setDuration(player.getDuration() * 1000)
      startPoll()
    } else if (state === S.CUED) {
      ui.setStatus('ready')
    } else if (state === S.PAUSED) {
      stopPoll()
    } else if (state === S.ENDED) {
      stopPoll()
      latest().onEnded()
    }
  }

  // Sin vídeo para esta canción. Si es algo puntual, salta a la siguiente; si
  // el problema es general (sin clave, cuota agotada), se queda parado.
  function fail(t, message, { fatal = false } = {}) {
    if (t !== token) return
    active = false
    ui.setNotice(message)
    ui.setStatus('error')
    if (fatal || ++skips > MAX_SKIPS) return
    setTimeout(() => t === token && latest().onEnded(), 1500)
  }

  async function playNextCandidate(t) {
    const id = candidates.shift()
    if (!id) return fail(t, 'Ningún vídeo de YouTube se pudo reproducir aquí.')
    const p = await getPlayer()
    if (t !== token) return
    active = true
    if (latest().isPlaying) p.loadVideoById(id)
    else p.cueVideoById(id)
  }

  return {
    async load(track) {
      const t = ++token
      stopAll()
      if (!isPlayable(track)) return
      // Mixtapes de NTS Channels: el vídeo ya es conocido, no hace falta buscar.
      // Al terminar (evento ENDED de onStateChange) la app pasa a la siguiente
      // mezcla y se carga en este mismo iframe con loadVideoById.
      if (track.youtubeId) {
        candidates = [track.youtubeId]
        ui.setSource('youtube')
        return playNextCandidate(t)
      }
      if (!isYoutubeConfigured) {
        return fail(t, 'Falta la clave de YouTube: añádela en «Claves de API».', { fatal: true })
      }
      try {
        const ids = await findVideos(track.title, track.artist)
        if (t !== token) return
        if (ids.length === 0) return fail(t, 'No está en YouTube.')
        candidates = ids
        ui.setSource('youtube')
        return playNextCandidate(t)
      } catch (err) {
        if (err instanceof QuotaError) return fail(t, err.message, { fatal: true })
        return fail(t, `YouTube: ${err.message}`)
      }
    },

    setPlaying(playing) {
      if (!active || !player) return
      if (playing) player.playVideo()
      else player.pauseVideo()
    },

    setVolume(v) {
      player?.setVolume(v)
    },

    seek(ms) {
      if (active) player?.seekTo(ms / 1000, true)
    },

    destroy() {
      token++
      stopAll()
      player?.destroy()
      player = null
      playerPromise = null
      ui.dock.current?.replaceChildren()
    },
  }
}

export default function usePlayback(track, isPlaying, volume, onEnded, dockRef) {
  const [position, setPosition] = useState(0)
  const [duration, setDuration] = useState(track?.durationMs ?? 0)
  const [status, setStatus] = useState('idle') // loading | ready | error
  const [source, setSource] = useState(null) // youtube | demo
  const [notice, setNotice] = useState(null)
  const [trackId, setTrackId] = useState(track?.id)
  const latest = useRef({ isPlaying, volume, onEnded })

  // Reinicio al cambiar de canción durante el render (sin efecto en cascada).
  if (trackId !== track?.id) {
    setTrackId(track?.id)
    setPosition(0)
    setDuration(track?.durationMs ?? 0)
    setStatus(isPlayable(track) ? 'loading' : 'ready')
    setSource(track && !isPlayable(track) ? 'demo' : null)
    setNotice(null)
  }

  const engine = useRef(null)

  useEffect(() => {
    latest.current = { isPlaying, volume, onEnded }
  }, [isPlaying, volume, onEnded])

  // Los efectos se ejecutan en orden: el motor existe antes que los siguientes.
  useEffect(() => {
    const e = createEngine({ setPosition, setDuration, setStatus, setSource, setNotice, latest, dock: dockRef })
    engine.current = e
    return () => e.destroy()
  }, [dockRef])
  useEffect(() => {
    engine.current.load(track)
  }, [track])
  useEffect(() => engine.current.setPlaying(isPlaying), [isPlaying])
  useEffect(() => engine.current.setVolume(volume), [volume])

  // Avance simulado para los datos de ejemplo.
  const simulated = source === 'demo'
  useEffect(() => {
    if (!simulated || !isPlaying) return
    const id = setInterval(() => setPosition((p) => p + 1000), 1000)
    return () => clearInterval(id)
  }, [simulated, isPlaying, track?.id])

  useEffect(() => {
    if (simulated && position >= track.durationMs) onEnded()
  }, [simulated, position, track, onEnded])

  const seek = (ms) => {
    setPosition(ms)
    engine.current.seek(ms)
  }

  // Comparte posición y "saltar a" con el panel de letras.
  const currentId = track?.id ?? null
  useEffect(() => {
    playbackClock.publish({ trackId: currentId, position, duration })
  }, [currentId, position, duration])
  useEffect(() => {
    playbackClock.setSeeker((ms) => {
      setPosition(ms)
      engine.current?.seek(ms)
    })
  }, [])

  return { position, duration, status, source, notice, seek }
}
