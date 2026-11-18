// Carátula siempre cuadrada: la imagen se recorta (object-cover) en vez de
// estirarse. Sin imagen, un degradado con una nota musical.
// Deezer sirve la misma portada en varios tamaños; con srcset el navegador
// solo descarga la de 500 px en pantallas de alta densidad.
function srcSetFor(url) {
  if (!url?.includes('/250x250-')) return undefined
  return `${url} 1x, ${url.replace('/250x250-', '/500x500-')} 2x`
}

export default function CoverArt({ track, className = '' }) {
  const [from, to] = track.palette ?? ['var(--color-accent-wash)', 'var(--color-accent-soft)']

  return (
    <div
      className={`relative aspect-square shrink-0 overflow-hidden ${className}`}
      style={{ backgroundImage: `linear-gradient(135deg, ${from}, ${to})` }}
    >
      {track.cover ? (
        <img
          src={track.cover}
          srcSet={srcSetFor(track.cover)}
          alt=""
          loading="lazy"
          decoding="async"
          draggable="false"
          crossOrigin="anonymous"
          className="absolute inset-0 size-full object-cover"
        />
      ) : (
        <svg
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.8"
          strokeLinecap="round"
          strokeLinejoin="round"
          aria-hidden="true"
          className="absolute top-1/2 left-1/2 size-[38%] -translate-x-1/2 -translate-y-1/2 text-fg/25"
        >
          <path d="M9 18V6l10-2v12" />
          <circle cx="6.5" cy="18" r="2.5" />
          <circle cx="16.5" cy="16" r="2.5" />
        </svg>
      )}
    </div>
  )
}
