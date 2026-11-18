import { currentWindow } from '../../lib/desktop'

// Bordes invisibles para redimensionar la ventana sin decoraciones: cada uno
// delega en el gestor de ventanas de Linux, así que no hay cálculo en JS.
const EDGES = [
  ['North', 'top-0 inset-x-3 h-1.5 cursor-n-resize'],
  ['South', 'bottom-0 inset-x-3 h-1.5 cursor-s-resize'],
  ['West', 'left-0 inset-y-3 w-1.5 cursor-w-resize'],
  ['East', 'right-0 inset-y-3 w-1.5 cursor-e-resize'],
  ['NorthWest', 'top-0 left-0 size-3 cursor-nw-resize'],
  ['NorthEast', 'top-0 right-0 size-3 cursor-ne-resize'],
  ['SouthWest', 'bottom-0 left-0 size-3 cursor-sw-resize'],
  ['SouthEast', 'bottom-0 right-0 size-3 cursor-se-resize'],
]

export default function ResizeHandles() {
  const start = (direction) => (e) => {
    if (e.button !== 0) return
    e.preventDefault()
    currentWindow().then((win) => win.startResizeDragging(direction))
  }

  return EDGES.map(([direction, cls]) => (
    <div key={direction} aria-hidden="true" onPointerDown={start(direction)} className={`fixed z-50 ${cls}`} />
  ))
}
