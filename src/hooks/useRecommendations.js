import { useCallback, useEffect, useRef, useState } from 'react'
import { buildSection, getTasteProfile, REFRESH_PREFIXES, SECTIONS } from '../lib/recommendations'
import { clearCache } from '../lib/storage'

const initial = () => SECTIONS.map((s) => ({ ...s, status: 'loading', description: '', tracks: [] }))

// Carga las 4 secciones en paralelo y pinta cada una en cuanto está lista.
// Los gustos se leen por ref: cada reproducción actualiza el historial y no
// debe relanzar el motor; solo `refresh()` lo hace.
export default function useRecommendations(taste, enabled) {
  const [sections, setSections] = useState(initial)
  const [profileError, setProfileError] = useState(null)
  const [version, setVersion] = useState(0)
  const running = useRef(0)
  const tasteRef = useRef(taste)

  useEffect(() => {
    tasteRef.current = taste
  }, [taste])

  useEffect(() => {
    if (!enabled) return
    const run = ++running.current
    const update = (id, patch) =>
      run === running.current && setSections((prev) => prev.map((s) => (s.id === id ? { ...s, ...patch } : s)))

    getTasteProfile(tasteRef.current)
      .then((profile) => {
        for (const { id } of SECTIONS) {
          buildSection(id, profile)
            .then((result) =>
              update(id, {
                status: result.tracks.length ? 'ready' : 'empty',
                description: result.description,
                tracks: result.tracks,
              }),
            )
            .catch((err) => update(id, { status: 'error', error: err.message }))
        }
      })
      .catch((err) => {
        if (run !== running.current) return
        setProfileError(err.message)
        setSections((prev) => prev.map((s) => ({ ...s, status: 'empty' })))
      })
  }, [enabled, version])

  const refresh = useCallback(() => {
    clearCache(REFRESH_PREFIXES)
    setProfileError(null)
    setSections(initial())
    setVersion((v) => v + 1)
  }, [])

  return { sections, profileError, refresh }
}
