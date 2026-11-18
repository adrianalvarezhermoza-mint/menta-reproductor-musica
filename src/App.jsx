import { useCallback, useEffect, useMemo, useRef, useState } from 'react'
import AlbumPanel from './components/album/AlbumPanel'
import HomeView from './components/home/HomeView'
import OnboardingView from './components/home/OnboardingView'
import CyberMintView from './components/home/CyberMintView'
import NtsChannels from './components/home/NtsChannels'
import SectionView from './components/home/SectionView'
import ResizeHandles from './components/layout/ResizeHandles'
import Sidebar from './components/layout/Sidebar'
import TitleBar from './components/layout/TitleBar'
import LibraryView from './components/library/LibraryView'
import LyricsPanel from './components/lyrics/LyricsPanel'
import PlayerBar from './components/player/PlayerBar'
import SearchView from './components/search/SearchView'
import { mockSections } from './data/mockRecommendations'
import useRecommendations from './hooks/useRecommendations'
import useTaste from './hooks/useTaste'
import { isDesktop } from './lib/desktop'
import { isLastfmConfigured } from './lib/lastfm'
import {
  buildMore,
  buildSection,
  capsuleDive,
  CYBERMINT,
  getTasteProfile,
  tuneStation,
} from './lib/recommendations'
import { hasTaste } from './lib/taste'

const demo = !isLastfmConfigured

export default function App() {
  const { taste, setSeeds, recordPlay, toggleLike, toggleAlbum } = useTaste()
  const [editingTaste, setEditingTaste] = useState(false)
  const onboarding = !demo && (editingTaste || !hasTaste(taste))
  const live = useRecommendations(taste, !demo && !onboarding)
  const [view, setView] = useState('home') // home | section | cybermint | search | library
  const [expandedId, setExpandedId] = useState(null) // categoría abierta con "Ver más"
  const [searchQuery, setSearchQuery] = useState('')
  const [searchKind, setSearchKind] = useState('tracks')
  const [openAlbum, setOpenAlbum] = useState(null) // ficha del álbum en el panel lateral

  const sections = demo ? mockSections : live.sections
  const homeQueue = useMemo(() => sections.flatMap((s) => s.tracks), [sections])
  const likedIds = useMemo(() => new Set(taste.likes.map((l) => l.id)), [taste.likes])
  const savedAlbumIds = useMemo(() => new Set(taste.albums.map((a) => a.deezerAlbumId)), [taste.albums])

  // La cola es la lista desde la que pulsaste (inicio, búsqueda o biblioteca),
  // así "siguiente" sigue en el mismo contexto aunque cambies de vista.
  const [queue, setQueue] = useState([])
  const [current, setCurrent] = useState(null)
  const [isPlaying, setIsPlaying] = useState(false)
  const liked = Boolean(current && likedIds.has(current.id))

  // Refs para que los callbacks sean estables y memo(TrackCard/TrackRow) no
  // repinte todas las filas en cada cambio.
  const currentRef = useRef(current)
  const queueRef = useRef(queue)
  useEffect(() => {
    currentRef.current = current
    queueRef.current = queue
  }, [current, queue])

  const startQueue = useCallback((track, list) => {
    if (currentRef.current?.id === track.id) {
      setIsPlaying((p) => !p)
      return
    }
    setCurrent(track)
    setQueue(list ?? [track])
    setIsPlaying(true)
  }, [])

  // Estación NTS sonando: al reproducir cualquier otra cosa, se apaga.
  const [station, setStation] = useState({ id: null, status: 'idle', error: null }) // tuning | on
  const play = useCallback(
    (track, list) => {
      setStation((s) => (s.id ? { id: null, status: 'idle', error: null } : s))
      startQueue(track, list)
    },
    [startQueue],
  )

  const step = useCallback((delta) => {
    const list = queueRef.current
    if (list.length === 0) return
    const i = list.findIndex((t) => t.id === currentRef.current?.id)
    setCurrent(list[(i + delta + list.length) % list.length])
  }, [])
  const next = useCallback(() => step(1), [step])
  const prev = useCallback(() => step(-1), [step])
  const togglePlay = useCallback(() => setIsPlaying((p) => !p), [])
  const [lyricsOpen, setLyricsOpen] = useState(false)
  const toggleLyrics = useCallback(() => setLyricsOpen((o) => !o), [])

  // Lo que suena alimenta el Mix de Ánimo y evita que se vuelva a recomendar.
  // Se registra una vez por canción, al empezar a sonar.
  const recordedId = useRef(null)
  useEffect(() => {
    // Las mezclas de horas no cuentan: no son canciones para el Mix de Ánimo.
    if (demo || !current || current.mix || !isPlaying || recordedId.current === current.id) return
    recordedId.current = current.id
    recordPlay(current)
  }, [current, isPlaying, recordPlay])

  const saveSeeds = useCallback(
    (seeds) => {
      setSeeds(seeds)
      setEditingTaste(false)
      live.refresh()
    },
    [setSeeds, live],
  )

  // Botón del Caos: una tanda aleatoria y nueva de "Cápsula Anónima" que
  // empieza a sonar de inmediato (las demás quedan como "siguiente").
  const [chaos, setChaos] = useState({ status: 'idle' })
  const runChaos = useCallback(async () => {
    setChaos({ status: 'loading' })
    try {
      const tracks = await capsuleDive(taste)
      setChaos({ status: 'done', title: tracks[0].title, artist: tracks[0].artist })
      play(tracks[0], tracks)
    } catch (err) {
      setChaos({ status: 'error', error: err.message })
    }
  }, [taste, play])

  const tune = useCallback(
    async (id) => {
      setStation({ id, status: 'tuning', error: null })
      try {
        const tracks = await tuneStation(id, taste)
        startQueue(tracks[0], tracks)
        setStation({ id, status: 'on', error: null })
      } catch (err) {
        setStation({ id: null, status: 'idle', error: err.message })
      }
    },
    [taste, startQueue],
  )
  const stationStates = station.id
    ? { [station.id]: station.status === 'tuning' ? 'tuning' : isPlaying ? 'playing' : 'paused' }
    : {}

  const navigate = useCallback((id) => {
    setView(id)
    setEditingTaste(false)
    setOpenAlbum(null)
  }, [])

  const seeMore = useCallback((id) => {
    setExpandedId(id)
    setView('section')
  }, [])
  const loadMore = useCallback(
    (excludeIds) => getTasteProfile(taste).then((profile) => buildMore(expandedId, profile, excludeIds)),
    [taste, expandedId],
  )
  const closeAlbum = useCallback(() => setOpenAlbum(null), [])

  // "Salir de la rutina" → TERMINAL SUDO CYBERMINT. La lista se cachea 6 h
  // como las de Inicio; reabrir el panel es instantáneo.
  const [cyber, setCyber] = useState({ status: 'idle', description: '', tracks: [] })
  const cyberSection = useMemo(() => ({ ...CYBERMINT, ...cyber }), [cyber])
  const breakRoutine = useCallback(() => {
    setView('cybermint')
    setOpenAlbum(null)
    setCyber((c) => (c.tracks.length ? c : { ...c, status: 'loading' }))
    getTasteProfile(taste)
      .then((profile) => buildSection('cybermint', profile))
      .then((r) => setCyber({ status: r.tracks.length ? 'ready' : 'empty', description: r.description, tracks: r.tracks }))
      .catch((err) => setCyber({ status: 'error', error: err.message, description: '', tracks: [] }))
  }, [taste])

  // Espacio = play/pausa, salvo cuando se está usando un control.
  useEffect(() => {
    const onKey = (e) => {
      if (e.code !== 'Space' || !currentRef.current) return
      if (e.target.closest('input, textarea, button, [contenteditable]')) return
      e.preventDefault()
      togglePlay()
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [togglePlay])

  const currentId = current?.id ?? null
  let main
  if (view === 'search') {
    main = (
      <SearchView
        query={searchQuery}
        onQueryChange={setSearchQuery}
        kind={searchKind}
        onKindChange={setSearchKind}
        currentId={currentId}
        isPlaying={isPlaying}
        likedIds={likedIds}
        onPlay={play}
        onToggleLike={toggleLike}
        onOpenAlbum={setOpenAlbum}
        likesCount={taste.likes.length}
        albumsCount={taste.albums.length}
      />
    )
  } else if (view === 'library') {
    main = (
      <LibraryView
        likes={taste.likes}
        albums={taste.albums}
        currentId={currentId}
        isPlaying={isPlaying}
        onPlay={play}
        onToggleLike={toggleLike}
        onOpenAlbum={setOpenAlbum}
      />
    )
  } else if (view === 'cybermint') {
    main = (
      <CyberMintView
        section={cyberSection}
        queue={cyberSection.tracks}
        currentId={currentId}
        isPlaying={isPlaying}
        onPlay={play}
        onSeeMore={seeMore}
        onBack={() => setView('home')}
      />
    )
  } else if (view === 'section' && (expandedId === 'cybermint' || sections.some((s) => s.id === expandedId))) {
    main = (
      <SectionView
        key={expandedId}
        section={expandedId === 'cybermint' ? cyberSection : sections.find((s) => s.id === expandedId)}
        loadMore={loadMore}
        currentId={currentId}
        isPlaying={isPlaying}
        onPlay={play}
        onBack={() => setView(expandedId === 'cybermint' ? 'cybermint' : 'home')}
      />
    )
  } else if (onboarding) {
    main = (
      <OnboardingView
        initial={taste}
        onSave={saveSeeds}
        onCancel={hasTaste(taste) ? () => setEditingTaste(false) : null}
      />
    )
  } else {
    main = (
      <HomeView
        sections={sections}
        queue={homeQueue}
        currentId={currentId}
        isPlaying={isPlaying}
        onPlay={play}
        onRefresh={demo ? null : live.refresh}
        onChaos={demo ? null : runChaos}
        onBreakRoutine={demo ? null : breakRoutine}
        onSeeMore={demo ? null : seeMore}
        chaos={chaos}
        footer={
          demo ? null : (
            <NtsChannels states={stationStates} error={station.error} onTune={tune} onTogglePlay={togglePlay} />
          )
        }
        error={live.profileError}
      />
    )
  }

  return (
    <div className="flex h-full flex-col">
      {isDesktop && <TitleBar />}
      {isDesktop && <ResizeHandles />}
      <div className={`flex min-h-0 flex-1 flex-col gap-2 p-2 ${isDesktop ? 'pt-0' : ''}`}>
        <div className="relative flex min-h-0 flex-1 gap-2">
          <Sidebar
            active={view === 'section' || view === 'cybermint' ? 'home' : view}
            onNavigate={navigate}
            likesCount={taste.likes.length + taste.albums.length}
            taste={taste}
            demo={demo}
            onEditTaste={() => {
              setView('home')
              setEditingTaste(true)
            }}
          />
          {main}
          {lyricsOpen && <LyricsPanel track={current} onClose={toggleLyrics} />}
          {openAlbum && (
            <AlbumPanel
              key={openAlbum.deezerAlbumId}
              summary={openAlbum}
              saved={savedAlbumIds.has(openAlbum.deezerAlbumId)}
              likedIds={likedIds}
              currentId={currentId}
              isPlaying={isPlaying}
              onPlay={play}
              onToggleLike={toggleLike}
              onToggleSave={toggleAlbum}
              onClose={closeAlbum}
            />
          )}
        </div>
        <PlayerBar
          track={current}
          isPlaying={isPlaying}
          liked={liked}
          lyricsOpen={lyricsOpen}
          onToggleLyrics={toggleLyrics}
          onToggleLike={toggleLike}
          onTogglePlay={togglePlay}
          onPrev={prev}
          onNext={next}
        />
      </div>
    </div>
  )
}
