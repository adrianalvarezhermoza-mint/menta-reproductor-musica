import { useCallback, useEffect, useState } from 'react'
import { loadTaste, saveTaste, withAlbumToggled, withLikeToggled, withPlay } from '../lib/taste'

export default function useTaste() {
  const [taste, setTaste] = useState(loadTaste)

  useEffect(() => saveTaste(taste), [taste])

  const setSeeds = useCallback(({ artists, lastfmUser }) => setTaste((t) => ({ ...t, artists, lastfmUser })), [])
  const recordPlay = useCallback((track) => setTaste((t) => withPlay(t, track)), [])
  const toggleLike = useCallback((track) => setTaste((t) => withLikeToggled(t, track)), [])
  const toggleAlbum = useCallback((album) => setTaste((t) => withAlbumToggled(t, album)), [])

  return { taste, setSeeds, recordPlay, toggleLike, toggleAlbum }
}
