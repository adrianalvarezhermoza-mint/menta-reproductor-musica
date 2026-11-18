import { HomeIcon, LibraryIcon, SearchIcon } from '../ui/Icons'
import ASCII_1 from './ascii-1.txt?raw'
import AsciiArt from '../ascii/AsciiArt'
import ApiKeysPanel from './ApiKeysPanel'
import AppearancePanel from './AppearancePanel'

const NAV = [
  { id: 'home', label: 'Inicio', Icon: HomeIcon },
  { id: 'search', label: 'Buscar', Icon: SearchIcon },
  { id: 'library', label: 'Biblioteca', Icon: LibraryIcon },
]

export default function Sidebar({ active = 'home', onNavigate, likesCount, taste, demo, onEditTaste }) {
  return (
    <aside className="glass hidden w-60 shrink-0 flex-col p-4 md:flex">
      <div className="mb-5 flex flex-col items-center gap-2 pt-1">
        <img
          src="/icon-lg.webp"
          alt=""
          width="112"
          height="112"
          className="size-28 rounded-[1.75rem] shadow-lg shadow-black/20 ring-1 ring-white/40 [@media(max-height:620px)]:size-16 [@media(max-height:620px)]:rounded-2xl"
        />
        <span className="font-display text-3xl tracking-wide text-fg">Menta</span>
        {/* ASCII_1 (layout/ascii-1.txt): pequeño para que quepa en la barra. En
            ventanas bajas se oculta y el logo se reduce, para que Personalizar
            no quede tapado por el reproductor. */}
        <AsciiArt
          text={ASCII_1}
          className="mt-1 max-w-full overflow-hidden text-[6px] [@media(max-height:700px)]:hidden"
        />
      </div>

      <nav aria-label="Principal">
        <ul className="space-y-1">
          {NAV.map(({ id, label, Icon }) => {
            const isActive = id === active
            return (
              <li key={id}>
                <button
                  type="button"
                  onClick={() => onNavigate(id)}
                  aria-current={isActive ? 'page' : undefined}
                  className={`flex w-full items-center gap-3 rounded-xl px-3 py-2.5 text-sm font-medium transition-colors ${
                    isActive
                      ? 'bg-accent/10 text-fg'
                      : 'text-fg-muted hover:bg-fg/[0.04] hover:text-fg'
                  }`}
                >
                  <Icon className={`size-5 ${isActive ? 'text-accent' : ''}`} />
                  {label}
                  {id === 'library' && likesCount > 0 && (
                    <span className="ml-auto text-xs text-fg-muted tabular-nums">{likesCount}</span>
                  )}
                </button>
              </li>
            )
          })}
        </ul>
      </nav>

      <div className="mt-auto pt-4">
        {demo ? (
          <div className="rounded-xl border border-accent/10 bg-accent/[0.04] p-3 text-xs leading-relaxed text-fg-soft">
            <p className="font-medium text-fg">Modo demostración</p>
            <p className="mt-1">
              Falta tu clave de Last.fm: pulsa la <span className="text-accent">llave</span> junto a Personalizar.
              Mostrando datos de ejemplo.
            </p>
          </div>
        ) : (
          taste && (
            <div className="rounded-xl border border-line p-3 text-xs leading-relaxed">
              <p className="font-medium text-fg">Tus gustos</p>
              <p className="mt-1 line-clamp-2 text-fg-muted">
                {[...taste.artists, taste.lastfmUser && `Last.fm: ${taste.lastfmUser}`].filter(Boolean).join(' · ') ||
                  'Sin artistas todavía'}
              </p>
              <button type="button" onClick={onEditTaste} className="mt-2 font-medium text-accent hover:text-fg">
                Editar
              </button>
            </div>
          )
        )}
        {/* Personalizar y la llave comparten fila: la barra no crece. El panel
            de claves se ancla a esta fila (relative). */}
        <div className="relative mt-2 flex items-center gap-1">
          <div className="min-w-0 flex-1">
            <AppearancePanel />
          </div>
          <ApiKeysPanel highlight={demo} />
        </div>
      </div>
    </aside>
  )
}
