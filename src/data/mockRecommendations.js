// Datos de ejemplo con la misma forma normalizada que devolverá la capa de datos:
// { id, title, artist, album, cover, durationMs, palette }.
// Canciones y artistas inventados; se reemplazan al conectar la API.

const PALETTES = [
  ['#f472b6', '#7c3aed'],
  ['#fb923c', '#b91c1c'],
  ['#38bdf8', '#1e3a8a'],
  ['#a3e635', '#166534'],
  ['#facc15', '#c2410c'],
  ['#2dd4bf', '#0f766e'],
  ['#c084fc', '#312e81'],
  ['#f87171', '#4c0519'],
  ['#e2e8f0', '#475569'],
  ['#fda4af', '#9d174d'],
]

function makeTracks(prefix, items) {
  return items.map(([title, artist, album], i) => ({
    id: `${prefix}-${i}`,
    title,
    artist,
    album,
    cover: null,
    durationMs: 150_000 + ((i * 37_000) % 120_000),
    palette: PALETTES[(i + prefix.length) % PALETTES.length],
  }))
}

export const mockSections = [
  {
    id: 'genre',
    title: 'Onda Estática',
    description: 'Lo nuevo dentro de los géneros que escuchas ahora mismo.',
    tracks: makeTracks('genre', [
      ['Luz de Neón', 'Marea Baja', 'Ciudad Sumergida'],
      ['Kilómetro Cero', 'Los Faros', 'Ruta Norte'],
      ['Polvo de Estrellas', 'Ámbar Club', 'Órbita'],
      ['Sin Cobertura', 'Valle Eco', 'Señales'],
      ['Domingo Lento', 'Cassette Azul', 'Lado B'],
      ['Ventana Abierta', 'Nube Ocho', 'Interiores'],
      ['Fiebre Tropical', 'Sol de Medianoche', 'Calor'],
      ['Ruido Blanco', 'Estática', 'Frecuencias'],
    ]),
  },
  {
    id: 'affinity',
    title: 'Frecuencia de Afinidad',
    description: 'Artistas cercanos a tus 3 favoritos, sin repetir a tus favoritos.',
    tracks: makeTracks('affinity', [
      ['Corazón de Vidrio', 'Lumen', 'Prisma'],
      ['Mar Adentro', 'Pájaro Azul', 'Litoral'],
      ['Tarde Naranja', 'Los Girasoles', 'Verano'],
      ['Eco Lejano', 'Bruma', 'Montaña'],
      ['Ciudad Dormida', 'Farola', 'Nocturno'],
      ['Primer Tren', 'Andén 4', 'Estaciones'],
      ['Papel Mojado', 'Tinta Roja', 'Cartas'],
      ['Hilo Rojo', 'Destino Sur', 'Cruces'],
    ]),
  },
  {
    id: 'mood',
    title: 'Mix de Ánimo Dinámico',
    description: 'Energía y vibra ajustadas a cómo suena tu día.',
    tracks: makeTracks('mood', [
      ['Despegue', 'Turbina', 'Altitud'],
      ['Respira', 'Calma Chicha', 'Pausa'],
      ['Saltar Charcos', 'Lluvia Fina', 'Otoño'],
      ['Motor', 'Asfalto', 'Velocidad'],
      ['Flotar', 'Ingravidez', 'Espacio'],
      ['Bailar Sola', 'Espejo', 'Reflejos'],
      ['Amanecer', 'Rocío', 'Primera Luz'],
      ['Latido', 'Pulso', 'Ritmo'],
    ]),
  },
  {
    id: 'hidden',
    title: 'Cápsula Anónima',
    description: 'Poco conocidas, muy bonitas. Fuera del radar comercial.',
    tracks: makeTracks('hidden', [
      ['Musgo', 'Bosque Húmedo', 'Raíces'],
      ['Faro Apagado', 'Costa Gris', 'Invierno'],
      ['Telar', 'Abuela Ana', 'Hilos'],
      ['Grillos', 'Campo Abierto', 'Agosto'],
      ['Luciérnaga', 'Noche Clara', 'Destellos'],
      ['Vela Encendida', 'Cera', 'Refugio'],
      ['Piedra Lisa', 'Río Manso', 'Cauce'],
      ['Semilla', 'Huerto', 'Brotes'],
    ]),
  },
  {
    id: 'vhs',
    title: 'VCR Chronos // VHS Vintage',
    variant: 'vhs',
    description: 'City pop japonés, synthwave y vaporwave: nostalgia analógica de los 80 y 90.',
    tracks: makeTracks('vhs', [
      ['Neón en Shibuya', 'Cinta Magnética', 'Lado A'],
      ['Autopista 1987', 'Retrovisor', 'Turbo'],
      ['Plaza Mall', 'Palmeras Rosas', 'Ｖａｐｏｒ'],
      ['Verano en Cassette', 'Walkman Club', 'Rebobinar'],
      ['Ciudad de Noche', 'Luces de Tokio', 'Medianoche'],
      ['Teletexto', 'Señal Analógica', 'Canal 3'],
      ['Atardecer Láser', 'Rejilla', 'Horizonte'],
      ['Eco de Neón', 'VHS-C', 'Pausa'],
    ]),
  },
]

// Mismo orden que la pantalla real (ver SECTIONS en lib/recommendations.js).
const ORDER = ['affinity', 'vhs', 'genre', 'hidden', 'mood']
mockSections.sort((a, b) => ORDER.indexOf(a.id) - ORDER.indexOf(b.id))
