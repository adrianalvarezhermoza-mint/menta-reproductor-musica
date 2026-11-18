import { memo } from 'react'

// Bloque de arte ASCII de texto plano: fuente monoespaciada, sin ajuste de
// línea y con interlineado 1 (leading-none) para que no se deforme.
// Mientras el .txt solo tenga su marcador ({ASCII_1}, {ASCII_2}…), no pinta
// nada y el hueco queda limpio.
const isPlaceholder = (text) => /^\s*\{ASCII_\d+\}\s*$/.test(text)

function AsciiArt({ text, className = '' }) {
  if (!text || isPlaceholder(text)) return null
  return (
    <pre aria-hidden="true" className={`m-0 font-mono leading-none whitespace-pre select-none ${className}`}>
      {text.replace(/\n+$/, '')}
    </pre>
  )
}

export default memo(AsciiArt)
