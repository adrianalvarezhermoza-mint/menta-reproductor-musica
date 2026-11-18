import { useCallback, useEffect, useLayoutEffect, useRef, useState } from 'react'
import { DOCK_HEIGHT, DOCK_WIDTH } from '../../hooks/usePlayback'
import { isDesktop } from '../../lib/desktop'
import { read, write } from '../../lib/storage'

const CORNERS = ['top-left', 'top-right', 'bottom-left', 'bottom-right']
const MARGIN = 16
const TITLEBAR = isDesktop ? 36 : 0
const PLAYER_ZONE = 104 // barra inferior (80) + separaciones

// Coordenadas de cada esquina dentro de la zona útil (entre la barra de título
// y el reproductor inferior).
function cornerXY(corner, card) {
  const w = card.offsetWidth
  const h = card.offsetHeight
  const x = corner.endsWith('left') ? MARGIN : window.innerWidth - w - MARGIN
  const y = corner.startsWith('top') ? TITLEBAR + MARGIN : window.innerHeight - h - PLAYER_ZONE
  return { x: Math.max(0, x), y: Math.max(TITLEBAR, y) }
}

function nearestCorner(x, y, card) {
  const cx = x + card.offsetWidth / 2
  const cy = y + card.offsetHeight / 2
  const horizontal = cx < window.innerWidth / 2 ? 'left' : 'right'
  const vertical = cy < window.innerHeight / 2 ? 'top' : 'bottom'
  return `${vertical}-${horizontal}`
}

// Tarjeta flotante con el reproductor de YouTube. Se arrastra desde su cabecera
// y al soltarla se acopla a la esquina más cercana (que se recuerda). Durante
// el arrastre se escribe el transform directamente en el DOM: cero renders.
export default function VideoDock({ dockRef, visible, isPlaying }) {
  const cardRef = useRef(null)
  const drag = useRef(null)
  const [corner, setCorner] = useState(() => (CORNERS.includes(read('dock:corner')) ? read('dock:corner') : 'bottom-left'))

  const place = useCallback(
    (animate) => {
      const card = cardRef.current
      if (!card) return
      const { x, y } = cornerXY(corner, card)
      card.style.transition = animate ? 'transform 260ms cubic-bezier(.2,.8,.2,1)' : 'none'
      card.style.transform = `translate3d(${x}px, ${y}px, 0)`
    },
    [corner],
  )

  useLayoutEffect(() => place(true), [place])

  useEffect(() => {
    const onResize = () => place(false)
    window.addEventListener('resize', onResize)
    return () => window.removeEventListener('resize', onResize)
  }, [place])

  const moveTo = (next) => {
    setCorner(next)
    write('dock:corner', next)
  }

  const onPointerDown = (e) => {
    if (e.button !== 0) return
    const card = cardRef.current
    const rect = card.getBoundingClientRect()
    drag.current = { dx: e.clientX - rect.left, dy: e.clientY - rect.top, x: rect.left, y: rect.top }
    card.style.transition = 'none'
    e.currentTarget.setPointerCapture(e.pointerId)
  }

  const onPointerMove = (e) => {
    const d = drag.current
    if (!d) return
    const card = cardRef.current
    d.x = Math.min(Math.max(0, e.clientX - d.dx), window.innerWidth - card.offsetWidth)
    d.y = Math.min(Math.max(TITLEBAR, e.clientY - d.dy), window.innerHeight - card.offsetHeight)
    card.style.transform = `translate3d(${d.x}px, ${d.y}px, 0)`
  }

  const onPointerUp = () => {
    const d = drag.current
    if (!d) return
    drag.current = null
    const next = nearestCorner(d.x, d.y, cardRef.current)
    if (next === corner) place(true)
    else moveTo(next)
  }

  // Teclado: flechas para cambiar de esquina.
  const onKeyDown = (e) => {
    const [v, h] = corner.split('-')
    const next = {
      ArrowUp: `top-${h}`,
      ArrowDown: `bottom-${h}`,
      ArrowLeft: `${v}-left`,
      ArrowRight: `${v}-right`,
    }[e.key]
    if (!next) return
    e.preventDefault()
    if (next !== corner) moveTo(next)
  }

  return (
    <div
      ref={cardRef}
      className={`fixed top-0 left-0 z-30 rounded-2xl border border-line bg-surface p-2 shadow-2xl shadow-black/25 will-change-transform ${
        visible ? 'opacity-100' : 'pointer-events-none invisible opacity-0'
      }`}
    >
      <div
        role="button"
        tabIndex={visible ? 0 : -1}
        aria-label="Mover el vídeo. Arrastra o usa las flechas para cambiar de esquina."
        onPointerDown={onPointerDown}
        onPointerMove={onPointerMove}
        onPointerUp={onPointerUp}
        onPointerCancel={onPointerUp}
        onKeyDown={onKeyDown}
        className="mb-1.5 flex cursor-grab touch-none items-center justify-between gap-2 rounded-md px-1 py-0.5 text-[11px] text-fg-muted select-none active:cursor-grabbing"
      >
        <span className="flex items-center gap-1.5">
          <span className={`size-1.5 rounded-full ${isPlaying ? 'bg-accent' : 'bg-fg-muted'}`} />
          Sonando desde YouTube
        </span>
        <svg viewBox="0 0 24 24" fill="currentColor" className="size-3.5 opacity-60" aria-hidden="true">
          <circle cx="9" cy="6" r="1.5" />
          <circle cx="15" cy="6" r="1.5" />
          <circle cx="9" cy="12" r="1.5" />
          <circle cx="15" cy="12" r="1.5" />
          <circle cx="9" cy="18" r="1.5" />
          <circle cx="15" cy="18" r="1.5" />
        </svg>
      </div>
      {/* El iframe vive aquí dentro toda la sesión; moverlo no lo recarga. */}
      <div ref={dockRef} className="overflow-hidden rounded-lg bg-black" style={{ width: DOCK_WIDTH, height: DOCK_HEIGHT }} />
    </div>
  )
}
