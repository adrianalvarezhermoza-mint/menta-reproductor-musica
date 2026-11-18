import { useEffect, useState } from 'react'

const SAMPLE_SIZE = 16 // 16×16 = 256 píxeles: suficiente para un color medio y casi gratis.
const cache = new Map()

function averageColor(img) {
  const canvas = document.createElement('canvas')
  canvas.width = canvas.height = SAMPLE_SIZE
  const ctx = canvas.getContext('2d', { willReadFrequently: true })
  ctx.drawImage(img, 0, 0, SAMPLE_SIZE, SAMPLE_SIZE)
  const { data } = ctx.getImageData(0, 0, SAMPLE_SIZE, SAMPLE_SIZE)

  let r = 0
  let g = 0
  let b = 0
  let n = 0
  for (let i = 0; i < data.length; i += 4) {
    const max = Math.max(data[i], data[i + 1], data[i + 2])
    const min = Math.min(data[i], data[i + 1], data[i + 2])
    // Ignorar píxeles casi negros, casi blancos o grises: apagan el glow.
    if (max < 40 || min > 225 || max - min < 20) continue
    r += data[i]
    g += data[i + 1]
    b += data[i + 2]
    n++
  }
  if (n === 0) return null
  return `rgb(${Math.round(r / n)} ${Math.round(g / n)} ${Math.round(b / n)})`
}

// Devuelve el color dominante de la carátula, o `fallback` mientras carga,
// si no hay imagen o si el servidor no permite leerla (CORS).
export default function useDominantColor(src, fallback) {
  // Solo guardamos en estado el aviso de "ya está en caché"; el color se deriva.
  const [, setLoaded] = useState(null)

  useEffect(() => {
    if (!src || cache.has(src)) return

    let cancelled = false
    const img = new Image()
    img.crossOrigin = 'anonymous'
    img.decoding = 'async'
    img.onload = () => {
      let result = null
      try {
        result = averageColor(img)
      } catch {
        // Canvas "contaminado" por CORS: nos quedamos con el fallback.
      }
      cache.set(src, result)
      if (!cancelled) setLoaded(src)
    }
    img.onerror = () => cache.set(src, null)
    img.src = src

    return () => {
      cancelled = true
    }
  }, [src])

  return (src && cache.get(src)) || fallback
}
