// API pública de Deezer: sin cuenta ni clave. No envía cabeceras CORS, así que
// se usa su modo JSONP (una etiqueta <script> por petición, que se elimina al
// terminar). Límite oficial: 50 peticiones cada 5 s.
import { createQueue, sleep } from './queue'

const API = 'https://api.deezer.com'
const enqueue = createQueue({ concurrency: 4, minIntervalMs: 120 })
let counter = 0

function jsonp(path) {
  return new Promise((resolve, reject) => {
    const name = `__menta_dz_${++counter}`
    const script = document.createElement('script')
    const timer = setTimeout(() => finish(new Error('Deezer no responde')), 10_000)

    function finish(err, data) {
      clearTimeout(timer)
      delete window[name]
      script.remove()
      if (err) reject(err)
      else resolve(data)
    }

    window[name] = (data) => finish(null, data)
    script.onerror = () => finish(new Error('No se pudo contactar con Deezer'))
    script.src = `${API}${path}${path.includes('?') ? '&' : '?'}output=jsonp&callback=${name}`
    document.head.append(script)
  })
}

async function call(path, retries = 2) {
  const data = await jsonp(path)
  // Código 4 = cuota superada.
  if (data?.error?.code === 4 && retries > 0) {
    await sleep(1500)
    return call(path, retries - 1)
  }
  if (data?.error) throw new Error(`Deezer: ${data.error.message}`)
  return data
}

const get = (path) => enqueue(() => call(path))

const cover = (md5, size = 250) =>
  md5 ? `https://cdn-images.dzcdn.net/images/cover/${md5}/${size}x${size}-000000-80-0-0.jpg` : null

// Forma normalizada que consume la interfaz (la misma que los datos de ejemplo).
// Deezer solo aporta metadatos y carátula: el audio siempre sale de YouTube.
function normalizeTrack(t) {
  return {
    id: `dz-${t.id}`,
    deezerId: t.id,
    title: t.title,
    artist: t.artist.name,
    album: t.album?.title ?? '',
    albumId: t.album?.id ?? null,
    cover: cover(t.md5_image ?? t.album?.md5_image),
    durationMs: t.duration ? t.duration * 1000 : 0,
    lengthMs: t.duration ? t.duration * 1000 : null, // duración real de la canción completa
    link: t.link,
    rank: t.rank,
  }
}

function normalizeAlbum(a) {
  return {
    id: `dzal-${a.id}`,
    deezerAlbumId: a.id,
    title: a.title,
    artist: a.artist?.name ?? '',
    cover: cover(a.md5_image),
    year: a.release_date?.slice(0, 4) ?? null,
    trackCount: a.nb_tracks ?? null,
    type: a.record_type ?? 'album',
    link: a.link,
  }
}

const simplify = (s) =>
  s
    .toLowerCase()
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .replace(/\(.*?\)|\[.*?\]/g, '')
    .replace(/[^a-z0-9]+/g, ' ')
    .trim()

// Busca la canción que recomendó Last.fm. Exige que coincida el artista para no
// devolver una versión o un homónimo.
export async function findTrack(title, artist) {
  const data = await get(`/search?limit=10&q=${encodeURIComponent(`${artist} ${title}`)}`)
  const wantedArtist = simplify(artist)
  const wantedTitle = simplify(title)
  const items = (data.data ?? []).filter((t) => simplify(t.artist.name) === wantedArtist)
  const match = items.find((t) => simplify(t.title).startsWith(wantedTitle)) ?? items.find((t) => simplify(t.title).includes(wantedTitle))
  return match ? normalizeTrack(match) : null
}

// Búsqueda libre de canciones: una sola petición que ya trae carátula y lo
// necesario para reproducir.
export async function searchTracks(query, limit = 25) {
  const data = await get(`/search?limit=${limit}&q=${encodeURIComponent(query)}`)
  return (data.data ?? []).map(normalizeTrack)
}

export async function searchAlbums(query, limit = 24) {
  const data = await get(`/search/album?limit=${limit}&q=${encodeURIComponent(query)}`)
  return (data.data ?? []).map(normalizeAlbum)
}

// Álbum completo con su lista de canciones (en orden).
export async function getAlbum(albumId) {
  const data = await get(`/album/${albumId}`)
  const tracks = (data.tracks?.data ?? []).map((t) => normalizeTrack({ ...t, album: t.album ?? { id: data.id, title: data.title, md5_image: data.md5_image } }))
  return { album: normalizeAlbum(data), tracks }
}

export async function searchArtists(query, limit = 8) {
  const data = await get(`/search/artist?limit=${limit}&q=${encodeURIComponent(query)}`)
  return (data.data ?? []).map((a) => ({ id: a.id, name: a.name, picture: a.picture_medium, fans: a.nb_fan }))
}
