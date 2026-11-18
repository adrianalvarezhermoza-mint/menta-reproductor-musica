// Motor de recomendaciones. Last.fm decide QUÉ recomendar (similitud, etiquetas,
// oyentes) y Deezer localiza cada canción con su carátula y preview. Todo el
// cálculo pesado ocurre en sus servidores; aquí solo se filtra y mezcla un
// puñado de listas.
import { findTrack } from './deezer'
import * as lastfm from './lastfm'
import { cached } from './storage'
import { findMixes, isYoutubeConfigured } from './youtube'

const HOUR = 3_600_000
const DAY = 24 * HOUR
const PER_ROW = 8

// Orden de la pantalla de inicio. Los id no cambian aunque cambien los títulos
// (son las claves de la caché).
export const SECTIONS = [
  { id: 'affinity', title: 'Frecuencia de Afinidad' },
  { id: 'vhs', title: 'VCR Chronos // VHS Vintage', variant: 'vhs' },
  { id: 'genre', title: 'Onda Estática' },
  { id: 'hidden', title: 'Cápsula Anónima' },
  { id: 'mood', title: 'Mix de Ánimo Dinámico' },
]

// Canciones reales que solo están en YouTube (no en Deezer): sin carátula ni
// preview, pero reproducibles completas.
export const isPlayable = (track) => Boolean(track?.deezerId || track?.youtubeOnly || track?.youtubeId)

// Etiquetas de Last.fm que no describen un género.
const NOISE_TAGS = new Set([
  'seen live',
  'favorites',
  'favourite',
  'favorite',
  'love',
  'awesome',
  'beautiful',
  'male vocalists',
  'female vocalists',
  'male vocalist',
  'female vocalist',
  'singer-songwriter',
  'british',
  'american',
  'usa',
  'uk',
  'spanish',
  'canadian',
  'australian',
  'german',
  'french',
  '00s',
  '10s',
  '90s',
  '80s',
  '70s',
  '2010s',
  '2000s',
  'all',
  'under 2000 listeners',
])

const MOODS = {
  energetic: {
    label: 'Energía alta',
    seed: 'energetic',
    tags: ['energetic', 'upbeat', 'party', 'workout', 'dance', 'hype', 'fast', 'aggressive'],
  },
  happy: {
    label: 'Buen rollo',
    seed: 'happy',
    tags: ['happy', 'feel good', 'fun', 'summer', 'sunny', 'uplifting', 'catchy'],
  },
  chill: {
    label: 'Calma',
    seed: 'chill',
    tags: ['chill', 'chillout', 'relax', 'relaxing', 'mellow', 'calm', 'lo-fi', 'lofi', 'ambient', 'downtempo'],
  },
  melancholic: {
    label: 'Melancolía',
    seed: 'melancholic',
    tags: ['sad', 'melancholic', 'melancholy', 'depressing', 'emotional', 'heartbreak'],
  },
  dreamy: { label: 'Soñador', seed: 'dreamy', tags: ['dreamy', 'dream pop', 'atmospheric', 'ethereal', 'shoegaze'] },
  romantic: { label: 'Romántico', seed: 'romantic', tags: ['romantic', 'sensual', 'sexy', 'love songs'] },
}

// --- utilidades ------------------------------------------------------------

const key = (s) => s.toLowerCase().trim()
const trackKey = (t) => `${key(t.artist)}|${key(t.title)}`
const randInt = (min, max) => min + Math.floor(Math.random() * (max - min + 1))
const pick = (arr) => arr[Math.floor(Math.random() * arr.length)]

function shuffle(arr) {
  const a = [...arr]
  for (let i = a.length - 1; i > 0; i--) {
    const j = Math.floor(Math.random() * (i + 1))
    ;[a[i], a[j]] = [a[j], a[i]]
  }
  return a
}

// Intercala varias listas: a1, b1, c1, a2, b2… para que ninguna domine.
function interleave(lists) {
  const out = []
  for (let i = 0; lists.some((l) => i < l.length); i++) {
    for (const l of lists) if (i < l.length) out.push(l[i])
  }
  return out
}

function topByFrequency(items, n) {
  const counts = new Map()
  for (const { name, weight = 1 } of items) counts.set(name, (counts.get(name) ?? 0) + weight)
  return [...counts.entries()]
    .sort((a, b) => b[1] - a[1])
    .slice(0, n)
    .map(([name]) => name)
}

// Last.fm cambia poco: cachear sus respuestas varios días ahorra casi todas
// las peticiones en las recargas siguientes.
const similarArtists = (name) => cached(`lfm:similar:${key(name)}`, 7 * DAY, () => lastfm.getSimilarArtists(name, 30))
const artistTopTracks = (name) => cached(`lfm:top:${key(name)}`, 7 * DAY, () => lastfm.getArtistTopTracks(name, 5))
const artistListeners = (name) => cached(`lfm:listeners:${key(name)}`, 7 * DAY, () => lastfm.getArtistListeners(name))
const artistTags = (name) => cached(`lfm:atags:${key(name)}`, 7 * DAY, () => lastfm.getArtistTags(name))
const trackTags = (t) => cached(`lfm:ttags:${trackKey(t)}`, 7 * DAY, () => lastfm.getTrackTags(t.artist, t.title))
const tagTopTracks = (tag, page) =>
  cached(`lfm:tag:${key(tag)}:${page}`, 2 * DAY, () => lastfm.getTagTopTracks(tag, { limit: 50, page }))

// Subidas de karaoke que Deezer devuelve a veces como si fueran el original.
const KARAOKE = /karaoke|カラオケ|歌っちゃ王|instrumental version|originally performed/i
const isKaraoke = (t) => KARAOKE.test(`${t.title} ${t.artist} ${t.album}`)

// Canción que no está en Deezer: sin carátula, pero suena entera desde YouTube.
const youtubeOnlyTrack = (c) => ({
  id: `yt-${trackKey(c)}`,
  youtubeOnly: true,
  title: c.title,
  artist: c.artist,
  album: '',
  cover: null,
  durationMs: 0,
})

// Convierte candidatos {title, artist} en hasta `n` canciones reproducibles.
// Con `youtubeFallback`, las que no estén en Deezer se quedan como solo-YouTube.
async function resolveOnDeezer(candidates, profile, n, { youtubeFallback = false } = {}) {
  const fresh = candidates.filter((c) => c.title && c.artist && !profile.knownTracks.has(trackKey(c)))
  const found = await Promise.all(
    fresh
      .slice(0, n + 6)
      .map((c) =>
        cached(`dz:find:${trackKey(c)}`, 30 * DAY, () => findTrack(c.title, c.artist))
          .catch(() => null)
          .then((t) => t ?? (youtubeFallback ? youtubeOnlyTrack(c) : null)),
      ),
  )
  const seen = new Set()
  return found
    .filter((t) => {
      if (!t || seen.has(t.id) || profile.exclude?.has(t.id) || isKaraoke(t)) return false
      seen.add(t.id)
      return true
    })
    .slice(0, n)
}

// --- perfil de gustos ------------------------------------------------------

export function getTasteProfile(taste) {
  return cached('profile', 6 * HOUR, () => buildTasteProfile(taste))
}

async function buildTasteProfile(taste) {
  const user = taste.lastfmUser
  const [userTop, userRecent] = user
    ? await Promise.all([
        lastfm
          .getUserTopArtists(user)
          .then((a) => (a.length ? a : lastfm.getUserTopArtists(user, { period: 'overall' }))),
        lastfm.getUserRecentTracks(user).catch(() => []),
      ])
    : [[], []]

  // Primero los artistas que elegiste a mano; después los de tu Last.fm.
  const artists = [...new Map([...taste.artists, ...userTop].map((a) => [key(a), a])).values()]
  if (artists.length === 0) throw new Error('Elige al menos 3 artistas para empezar.')

  const tagLists = await Promise.all(artists.slice(0, 6).map((a) => artistTags(a).catch(() => [])))
  const genres = topByFrequency(
    tagLists.flatMap((tags, i) =>
      tags.filter((t) => !NOISE_TAGS.has(t)).map((t, j) => ({ name: t, weight: (6 - i) * (5 - j) })),
    ),
    3,
  )

  // "Lo que escuchas estos días": Last.fm si lo hay; si no, lo reproducido aquí.
  const recent = [...userRecent, ...taste.history].filter((t) => t.title && t.artist)

  return {
    favorites: artists.slice(0, 3),
    genres,
    recentTracks: recent.slice(0, 6),
    knownArtists: artists.map(key),
    // Ya escuchadas o guardadas: no se vuelven a recomendar.
    knownTracks: [...recent, ...taste.likes].map(trackKey),
  }
}

// Las Sets no sobreviven a JSON: se reconstruyen al usar el perfil.
function hydrate(profile) {
  return {
    ...profile,
    knownArtists: new Set(profile.knownArtists),
    knownTracks: new Set(profile.knownTracks),
  }
}

// --- secciones -------------------------------------------------------------

async function genreSection(p, n) {
  if (p.genres.length === 0) return { description: 'No encontramos géneros para tus artistas.', tracks: [] }
  const lists = await Promise.all(p.genres.map((g) => tagTopTracks(g, randInt(1, 3)).catch(() => [])))
  const candidates = interleave(lists.map((l) => shuffle(l.filter((t) => !p.knownArtists.has(key(t.artist))))))
  return {
    description: `Señales nuevas de ${p.genres.join(', ')}.`,
    tracks: await resolveOnDeezer(candidates, p, n),
  }
}

async function affinityArtists(p) {
  const lists = await Promise.all(p.favorites.map((a) => similarArtists(a).catch(() => [])))
  return lists.map((l) => l.filter((a) => !p.knownArtists.has(key(a.name))))
}

async function tracksFromArtists(names, p) {
  const tops = await Promise.all(names.map((n) => artistTopTracks(n).catch(() => [])))
  return tops
    .map((list) => list.filter((t) => !p.knownTracks.has(trackKey(t))))
    .filter((list) => list.length)
    .map((list) => pick(list))
}

async function affinitySection(p, n) {
  const similar = await affinityArtists(p)
  // Los más parecidos de cada favorito, barajados para variar en cada recarga.
  const depth = Math.max(12, Math.ceil(n / 2))
  const names = interleave(similar.map((l) => shuffle(l.slice(0, depth)))).map((a) => a.name)
  const candidates = await tracksFromArtists([...new Set(names)].slice(0, n + 4), p)
  return {
    description: `Sintonizada con ${p.favorites.join(', ')}, sin repetirlos.`,
    tracks: await resolveOnDeezer(candidates, p, n),
  }
}

async function hiddenSection(p, n) {
  // Candidatos menos obvios: posiciones bajas de la lista de similares.
  const similar = await affinityArtists(p)
  const pool = [...new Set(interleave(similar.map((l) => l.slice(8))).map((a) => a.name))]
  const sample = shuffle(pool).slice(0, Math.max(24, n * 2))
  const listeners = await Promise.all(sample.map((n) => artistListeners(n).catch(() => null)))
  const ranked = sample
    .map((name, i) => ({ name, listeners: listeners[i] }))
    .filter((a) => a.listeners)
    .sort((a, b) => a.listeners - b.listeners)

  let gems = ranked.filter((a) => a.listeners < 250_000)
  if (gems.length < 6) gems = ranked.filter((a) => a.listeners < 1_000_000)
  const candidates = await tracksFromArtists(
    gems.slice(0, n + 4).map((a) => a.name),
    p,
  )
  return {
    description: 'Artistas afines con pocos oyentes. Lo que no está en Deezer suena desde YouTube.',
    tracks: await resolveOnDeezer(candidates, p, n, { youtubeFallback: true }),
  }
}

function moodByHour() {
  const h = new Date().getHours()
  if (h < 7 || h >= 22) return 'chill'
  if (h < 12) return 'happy'
  if (h < 19) return 'energetic'
  return 'dreamy'
}

async function detectMood(p) {
  const tagLists = await Promise.all(p.recentTracks.map((t) => trackTags(t).catch(() => [])))
  const score = Object.fromEntries(Object.keys(MOODS).map((m) => [m, 0]))
  for (const tags of tagLists) {
    for (const { name, count } of tags) {
      for (const [mood, def] of Object.entries(MOODS)) {
        if (def.tags.includes(name)) score[mood] += count || 1
      }
    }
  }
  const [best, value] = Object.entries(score).sort((a, b) => b[1] - a[1])[0]
  return value > 0 ? { mood: best, fromHistory: true } : { mood: moodByHour(), fromHistory: false }
}

async function moodSection(p, n) {
  const { mood, fromHistory } = await detectMood(p)
  const def = MOODS[mood]
  // Páginas al azar de la etiqueta de ánimo, evitando la primera (la más comercial).
  const pages = shuffle([2, 3, 4, 5, 6]).slice(0, n > 12 ? 3 : 2)
  const lists = await Promise.all(pages.map((page) => tagTopTracks(def.seed, page).catch(() => [])))
  const candidates = interleave(lists.map((l) => shuffle(l.filter((t) => !p.knownArtists.has(key(t.artist))))))
  return {
    description: fromHistory
      ? `Tu vibra ahora: ${def.label}, según lo que escuchas estos días.`
      : `Vibra sugerida para esta hora: ${def.label}. Escucha unas canciones y se ajustará a ti.`,
    tracks: await resolveOnDeezer(candidates, p, n),
  }
}

// Estética retro. Las etiquetas "city pop", "synthwave" y "vaporwave" de
// Last.fm están contaminadas de K-pop y pop actual, así que city pop y
// vaporwave parten de artistas canónicos (y sus similares), y el synthwave de
// etiquetas que sí son limpias. Todo se cachea días: casi no hay peticiones.
const VHS_SEEDS = {
  cityPop: [
    'Tatsuro Yamashita',
    'Mariya Takeuchi',
    'Anri',
    'Taeko Ohnuki',
    'Miki Matsubara',
    'Junko Yagami',
    'Toshiki Kadomatsu',
  ],
  vaporwave: ['Macintosh Plus', 'Saint Pepsi', 'Luxury Elite', 'Blank Banshee', '2814'],
}
const SYNTH_TAGS = ['retrowave', 'outrun', 'future funk', 'italo disco']

async function seededArtists(seeds, count) {
  const seed = pick(seeds)
  const similar = await similarArtists(seed).catch(() => [])
  return [seed, ...shuffle(similar.slice(0, 15).map((a) => a.name)).slice(0, count)]
}

async function vhsSection(p, n) {
  const [cityPop, vapor, synthLists] = await Promise.all([
    seededArtists(VHS_SEEDS.cityPop, Math.max(4, Math.ceil(n / 2))).then((names) => tracksFromArtists(names, p)),
    seededArtists(VHS_SEEDS.vaporwave, Math.max(2, Math.ceil(n / 4))).then((names) => tracksFromArtists(names, p)),
    Promise.all(
      shuffle(SYNTH_TAGS)
        .slice(0, 2)
        .map((t) => tagTopTracks(t, randInt(1, 3)).catch(() => [])),
    ),
  ])
  const synth = interleave(synthLists.map(shuffle))
  return {
    description: 'City pop japonés, synthwave y vaporwave: nostalgia analógica de los 80 y 90.',
    tracks: await resolveOnDeezer(interleave([shuffle(cityPop), synth, shuffle(vapor)]), p, n),
  }
}

// --- TERMINAL SUDO CYBERMINT ("Salir de la rutina") -------------------------
// Electrónica retrofuturista: synth-disco, nu-disco y french touch. Parte de
// artistas canónicos (y sus similares) más etiquetas comprobadas en Last.fm.
const CYBER_SEEDS = [
  'Daft Punk',
  'Giorgio Moroder',
  'Todd Terje',
  'Lindstrøm',
  'Breakbot',
  'Cerrone',
  'Kavinsky',
  'Justice',
]
const CYBER_TAGS = ['nu disco', 'space disco', 'filter house', 'cosmic disco']

export const CYBERMINT = { id: 'cybermint', title: 'TERMINAL SUDO CYBERMINT', variant: 'terminal' }

async function cybermintSection(p, n) {
  const half = Math.ceil(n / 4)
  const [a, b, tagLists] = await Promise.all([
    seededArtists(CYBER_SEEDS, half).then((names) => tracksFromArtists(names, p)),
    seededArtists(CYBER_SEEDS, half).then((names) => tracksFromArtists(names, p)),
    Promise.all(
      shuffle(CYBER_TAGS)
        .slice(0, 2)
        .map((t) => tagTopTracks(t, randInt(1, 3)).catch(() => [])),
    ),
  ])
  return {
    description: 'synth-disco · nu-disco · french touch — sintetizadores melódicos para romper la rutina.',
    tracks: await resolveOnDeezer(interleave([shuffle(a), interleave(tagLists.map(shuffle)), shuffle(b)]), p, n, {
      youtubeFallback: true,
    }),
  }
}

const BUILDERS = {
  cybermint: cybermintSection,
  genre: genreSection,
  affinity: affinitySection,
  mood: moodSection,
  hidden: hiddenSection,
  vhs: vhsSection,
}

// --- Radio por etiquetas (NTS Channels) -------------------------------------

// Toma `pickTags` etiquetas al azar, baja a páginas al azar de cada una y, si
// `rare`, prioriza artistas con pocos oyentes. Lo que no está en Deezer se
// queda como solo-YouTube (el audio siempre sale de YouTube).
async function tagRadio(tags, taste, { n = 12, pickTags = 2, maxPage = 4, rare = false, maxListeners = Infinity } = {}) {
  const knownArtists = new Set(taste.artists.map(key))
  const profile = { knownTracks: new Set([...taste.history, ...taste.likes].map(trackKey)) }
  const chosenTags = shuffle(tags).slice(0, pickTags)
  // Las etiquetas pequeñas (p. ej. "jazzhop") no tienen páginas profundas: si
  // la página elegida sale vacía, se usa la primera.
  const page = async (t) => {
    const list = await tagTopTracks(t, randInt(1, maxPage)).catch(() => [])
    return list.length ? list : tagTopTracks(t, 1).catch(() => [])
  }
  const lists = await Promise.all(chosenTags.map(page))
  let candidates = interleave(lists.map((l) => shuffle(l.filter((t) => t.artist && !knownArtists.has(key(t.artist))))))

  if (rare || maxListeners < Infinity) {
    // Oyentes en Last.fm (cacheados 7 días): fuera los artistas masivos que
    // se cuelan por etiquetas mal puestas y, si `rare`, primero los de menos
    // de 150 000 oyentes.
    const sample = candidates.slice(0, n + 10)
    const listeners = await Promise.all(sample.map((c) => artistListeners(c.artist).catch(() => null)))
    const kept = sample.map((c, i) => ({ c, l: listeners[i] ?? 0 })).filter(({ l }) => l <= maxListeners)
    const isRare = ({ l }) => rare && l > 0 && l < 150_000
    candidates = [...kept.filter(isRare), ...kept.filter((x) => !isRare(x))].map(({ c }) => c)
  }
  const tracks = await resolveOnDeezer(candidates, profile, n, { youtubeFallback: true })
  return { tags: chosenTags, tracks }
}

// Estaciones fijas al final de Inicio. Las etiquetas se eligieron comprobando
// en Last.fm que no estén mezcladas con pop comercial.
export const STATIONS = [
  {
    id: 'lofi',
    name: 'Lo-Fi Mint',
    tagline: 'Menta Lo-Fi con menta fresca',
    tags: ['chillhop', 'lofi hip hop', 'jazzhop'],
    mixQuery: 'lofi hip hop chillhop jazzhop mix 3 hours',
  },
  {
    id: 'lane',
    name: 'Mint Lane',
    tagline: 'El camino de la menta y la paz',
    tags: ['psychedelic folk', 'new age', 'ambient', 'balearic'],
    mixQuery: 'psychedelic folk ambient 70s hippie mix 3 hours',
  },
  {
    id: 'lights',
    name: 'Mint Lights',
    tagline: 'Luces menta, tecno menta',
    tags: ['minimal techno', 'dub techno', 'acid house'],
    mixQuery: 'minimal techno dub techno underground mix 3 hours',
  },
  {
    id: 'expansions',
    name: 'Mint Expansions',
    tagline: 'Expande tu menta',
    tags: ['spiritual jazz', 'nu jazz', 'jazz fusion'],
    mixQuery: 'spiritual jazz nu jazz fusion mix 3 hours',
  },
]

// Cada mezcla larga se trata como una "canción" con su vídeo ya conocido: el
// reproductor no busca nada, solo carga el siguiente ID en el mismo iframe.
const mixTrack = (station, m) => ({
  id: `mix-${m.videoId}`,
  youtubeId: m.videoId,
  mix: true,
  title: m.title,
  artist: `${station.name} · ${m.channel}`,
  album: '',
  cover: `https://i.ytimg.com/vi/${m.videoId}/mqdefault.jpg`,
  durationMs: m.durationMs,
  lengthMs: m.durationMs,
})

// Cola secuencial de mixtapes (3–4 vídeos de 2–5 h, en orden aleatorio). Al
// acabar la última vuelve a la primera: radio infinita. Sin clave de YouTube
// (o sin mezclas), la estación cae en la radio de canciones por etiquetas.
export async function tuneStation(id, taste) {
  const station = STATIONS.find((s) => s.id === id)
  if (isYoutubeConfigured) {
    const mixes = await findMixes(station.id, station.mixQuery).catch(() => [])
    if (mixes.length >= 3) return shuffle(mixes).map((m) => mixTrack(station, m))
  }
  const { tracks } = await tagRadio(station.tags, taste, { n: 14, maxListeners: 1_500_000 })
  if (tracks.length === 0) throw new Error('La estación no tiene señal ahora. Prueba otra vez.')
  return tracks
}

// --- Botón del Caos ---------------------------------------------------------

// Una tanda nueva y aleatoria de "Cápsula Anónima" (artistas afines con pocos
// oyentes; lo que no está en Deezer suena desde YouTube), lista para sonar ya.
export async function capsuleDive(taste) {
  const profile = await getTasteProfile(taste)
  const tracks = await buildMore('hidden', profile, [], 6)
  if (tracks.length === 0) throw new Error('La cápsula salió vacía esta vez. Pulsa el Botón del Caos otra vez.')
  return tracks
}

// Cada sección se cachea por separado para poder pintarlas según terminan.
export function buildSection(id, profile) {
  return cached(
    `section:${id}`,
    6 * HOUR,
    () => BUILDERS[id](hydrate(profile), PER_ROW),
    (s) => s.tracks.length > 0,
  )
}

// "Ver más": una tanda nueva de la misma categoría sin repetir las que ya se
// ven (`excludeIds`). No se cachea: cada tanda es distinta.
export async function buildMore(id, profile, excludeIds, n = 16) {
  const p = { ...hydrate(profile), exclude: new Set(excludeIds) }
  const { tracks } = await BUILDERS[id](p, n)
  return tracks
}

// "Refrescar" vuelve a leer tus gustos y hace nuevas selecciones al azar, pero
// reutiliza las respuestas de Last.fm y las búsquedas de Deezer cacheadas.
export const REFRESH_PREFIXES = ['section:', 'profile']
