import { version } from '../../../package.json'
import usePreferences from '../../hooks/usePreferences'
import { isDesktop } from '../../lib/desktop'

// Pantalla vacía de Buscar al estilo fastfetch: el arte ASCII (si lo hay) a la
// izquierda y la "ficha técnica" de Menta a la derecha. Todo texto plano.
export default function Fastfetch({ likesCount, albumsCount, art }) {
  const { theme } = usePreferences()
  const rows = [
    ['Versión', version],
    ['Motor', isDesktop ? 'Tauri 2 · WebKitGTK' : 'Navegador'],
    ['Audio', 'YouTube IFrame API (completo)'],
    ['Datos', 'Last.fm · Deezer'],
    ['Letras', 'LRCLIB'],
    ['Tema', theme.label],
    ['Biblioteca', `${likesCount} canciones, ${albumsCount} álbumes`],
  ]

  return (
    <div className="mt-6 flex flex-wrap items-center gap-x-8 gap-y-4 px-2.5 font-mono text-xs" aria-hidden="true">
      {art}
      <div className="leading-relaxed">
        <p className="font-bold">
          <span className="text-accent">menta</span>
          <span className="text-fg-muted">@</span>
          <span className="text-accent">{isDesktop ? 'escritorio' : 'web'}</span>
        </p>
        <p className="text-fg-muted">{'-'.repeat(20)}</p>
        {rows.map(([k, v]) => (
          <p key={k}>
            <span className="font-bold text-accent">{k}</span>
            <span className="text-fg-muted">: </span>
            <span className="text-fg-soft">{v}</span>
          </p>
        ))}
        <p className="mt-2 flex">
          {['bg-fg', 'bg-accent', 'bg-accent-soft', 'bg-[#ff5a36]', 'bg-[#a78bfa]', 'bg-[#38bdf8]', 'bg-fg-muted'].map(
            (c) => (
              <span key={c} className={`inline-block h-3 w-5 ${c}`} />
            ),
          )}
        </p>
      </div>
    </div>
  )
}
