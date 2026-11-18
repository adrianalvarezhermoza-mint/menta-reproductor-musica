// Degradado radial para las calaveras ASCII: blanco/rojo encendido en el
// centro → carmesí → borgoña casi negro en los bordes.
//
//   node ascii/calaveras.mjs          → las imprime en la terminal (ANSI TrueColor)
//   node ascii/calaveras.mjs --html   → genera ascii/calaveras.html (CSS background-clip)
//   node ascii/calaveras.mjs --css    → muestra solo los radial-gradient calculados
//
// El centro del brillo no se adivina: se calcula con la "densidad de tinta" de
// cada carácter (M y ¶ pesan más que una coma), así cae donde la calavera es
// visualmente más masiva.

import { readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import process from 'node:process'
import { fileURLToPath } from 'node:url'

const DIR = dirname(fileURLToPath(import.meta.url))
const ART = [
  { file: 'calavera-grande.txt', name: 'Calavera de gran tamaño' },
  { file: 'calavera-satelite.txt', name: 'Calavera satélite' },
]

// Paleta pedida: centro claro, zona media carmesí, bordes que se funden con el negro.
const STOPS = [
  [0.0, '#ffffff'],
  [0.16, '#ff3333'],
  [0.42, '#e60000'],
  [0.68, '#800000'],
  [0.86, '#4a0000'],
  [1.0, '#2b0000'],
]

// Una celda de texto mide aprox. el doble de alto que de ancho: las filas se
// escalan ×2 para que el degradado sea redondo en pantalla y no un óvalo.
const CELL_ASPECT = 2

const DENSE = new Set([...'MWNBDH#@¶%&'])
const MEDIUM = new Set([...'dbpqgP96420OZIiFnmuwyjl1tTLX²ºª'])

function ink(ch) {
  if (ch === ' ') return 0
  if (DENSE.has(ch)) return 1
  if (MEDIUM.has(ch)) return 0.6
  return 0.25 // puntuación y trazos finos
}

function load(file) {
  const lines = readFileSync(join(DIR, file), 'utf8').replace(/\n+$/, '').split('\n')
  return { lines, width: Math.max(...lines.map((l) => [...l].length)), height: lines.length }
}

// Centro de masa y dispersión de la tinta (en columnas y filas).
function analyze({ lines }) {
  let total = 0
  let sx = 0
  let sy = 0
  lines.forEach((line, y) =>
    [...line].forEach((ch, x) => {
      const w = ink(ch)
      total += w
      sx += w * (x + 0.5)
      sy += w * (y + 0.5)
    }),
  )
  const cx = sx / total
  const cy = sy / total
  let vx = 0
  let vy = 0
  lines.forEach((line, y) =>
    [...line].forEach((ch, x) => {
      const w = ink(ch)
      vx += w * (x + 0.5 - cx) ** 2
      vy += w * (y + 0.5 - cy) ** 2
    }),
  )
  // Radio ≈ 2,2 desviaciones típicas: abarca casi toda la silueta, de modo
  // que solo los extremos llegan al borgoña oscuro.
  return { cx, cy, rx: 2.2 * Math.sqrt(vx / total), ry: 2.2 * Math.sqrt(vy / total) }
}

const hex = (h) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16))

function colorAt(t) {
  t = Math.min(Math.max(t, 0), 1)
  for (let i = 1; i < STOPS.length; i++) {
    const [t1, c1] = STOPS[i]
    if (t <= t1) {
      const [t0, c0] = STOPS[i - 1]
      const k = (t - t0) / (t1 - t0)
      const a = hex(c0)
      const b = hex(c1)
      return a.map((v, j) => Math.round(v + (b[j] - v) * k))
    }
  }
  return hex(STOPS.at(-1)[1])
}

// --- Opción B: terminal con color de 24 bits por carácter --------------------

function toAnsi(art, geo) {
  // Radio común en "unidades de pantalla" para que el brillo sea circular.
  const r = Math.max(geo.rx, geo.ry * CELL_ASPECT)
  return art.lines
    .map((line, y) => {
      let out = ''
      let last = ''
      ;[...line].forEach((ch, x) => {
        if (ch === ' ') {
          out += ch
          return
        }
        const dx = x + 0.5 - geo.cx
        const dy = (y + 0.5 - geo.cy) * CELL_ASPECT
        const [R, G, B] = colorAt(Math.hypot(dx, dy) / r)
        const code = `\x1b[38;2;${R};${G};${B}m`
        if (code !== last) out += code
        last = code
        out += ch
      })
      return out + '\x1b[0m'
    })
    .join('\n')
}

// --- Opción A: CSS con background-clip: text ----------------------------------

function cssGradient(art, geo) {
  // Porcentajes relativos a la caja del <pre>, que mide exactamente
  // `width` caracteres × `height` líneas (display: inline-block).
  const px = ((geo.cx / art.width) * 100).toFixed(1)
  const py = ((geo.cy / art.height) * 100).toFixed(1)
  const r = Math.max(geo.rx, geo.ry * CELL_ASPECT)
  const rx = ((r / art.width) * 100).toFixed(1)
  const ry = ((r / CELL_ASPECT / art.height) * 100).toFixed(1)
  const stops = STOPS.map(([t, c]) => `${c} ${Math.round(t * 100)}%`).join(', ')
  return `radial-gradient(ellipse ${rx}% ${ry}% at ${px}% ${py}%, ${stops})`
}

const escapeHtml = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')

function toHtml(items) {
  const blocks = items
    .map(
      ({ art, name, gradient }) => `    <figure>
      <pre class="skull" style="background-image: ${gradient}">${escapeHtml(art.lines.join('\n'))}</pre>
      <figcaption>${name}</figcaption>
    </figure>`,
    )
    .join('\n')
  return `<!doctype html>
<html lang="es">
  <head>
    <meta charset="utf-8" />
    <title>Calaveras ASCII</title>
    <style>
      body {
        margin: 0;
        min-height: 100vh;
        display: flex;
        flex-wrap: wrap;
        align-items: center;
        justify-content: center;
        gap: 3rem;
        padding: 2rem;
        background: #000;
        color: #6b1a1a;
        font: 13px/1.5 system-ui, sans-serif;
      }
      figure {
        margin: 0;
        text-align: center;
      }
      .skull {
        display: inline-block; /* la caja mide justo el arte: el % del degradado cae en su sitio */
        margin: 0;
        text-align: left;
        font: 14px/1.15 Consolas, 'Fira Code', 'JetBrains Mono', 'Courier New', monospace;
        white-space: pre; /* sin ajuste de línea */
        background-repeat: no-repeat;
        -webkit-background-clip: text;
        background-clip: text;
        -webkit-text-fill-color: transparent;
        color: transparent;
      }
    </style>
  </head>
  <body>
${blocks}
  </body>
</html>
`
}

const items = ART.map(({ file, name }) => {
  const art = load(file)
  const geo = analyze(art)
  return { art, name, geo, gradient: cssGradient(art, geo) }
})

const mode = process.argv[2]
if (mode === '--html') {
  const out = join(DIR, 'calaveras.html')
  writeFileSync(out, toHtml(items))
  console.log(`Escrito ${out}`)
} else if (mode === '--css') {
  for (const { name, gradient, geo } of items) {
    console.log(`/* ${name}: centro de tinta en col ${geo.cx.toFixed(1)}, fila ${geo.cy.toFixed(1)} */`)
    console.log(`background-image: ${gradient};\n`)
  }
} else {
  for (const { name, art, geo } of items) {
    console.log(`\n${name}\n`)
    console.log(toAnsi(art, geo))
  }
  console.log()
}
