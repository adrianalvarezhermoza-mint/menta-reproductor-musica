import RecommendationRow from './RecommendationRow'

const BOOT = [
  ['menta@cybermint:~$ ', 'sudo salir-de-la-rutina'],
  ['[sudo] contraseña para menta: ', '********'],
  ['> cargando sintetizadores analógicos ', '........ OK'],
  ['> calibrando bola de espejos ', '............. OK'],
  ['> vocoder en modo robot ', '................. OK'],
  ['> rutina ', '................................ ELIMINADA'],
]

// Panel "TERMINAL SUDO CYBERMINT": synth-disco y nu-disco con marco de
// monitor de fósforo verde. El parpadeo vive en el contenedor (no hace scroll),
// así el efecto no se mueve al desplazar la lista.
export default function CyberMintView({ section, queue, currentId, isPlaying, onPlay, onSeeMore, onBack }) {
  const ready = section.tracks.length > 0

  return (
    <div className="terminal-view relative min-w-0 flex-1 overflow-hidden">
      <main className="scroll-thin relative h-full overflow-y-auto px-3 py-6 font-mono sm:px-6">
        <header className="mb-6 px-2.5">
          <button
            type="button"
            onClick={onBack}
            className="mb-4 text-xs font-bold tracking-widest text-fg-muted uppercase hover:text-accent"
          >
            ← exit
          </button>
          <h1 className="terminal-glow text-2xl font-bold tracking-widest text-fg sm:text-3xl">
            TERMINAL SUDO CYBERMINT
            <span aria-hidden="true" className="terminal-cursor">
              █
            </span>
          </h1>
          <pre aria-hidden="true" className="mt-4 text-[11px] leading-relaxed whitespace-pre-wrap text-fg-muted">
            {BOOT.map(([a, b]) => (
              <span key={a}>
                {a}
                <span className="text-accent">{b}</span>
                {'\n'}
              </span>
            ))}
          </pre>
          <div className="mt-4 flex flex-wrap items-center gap-3">
            <button
              type="button"
              onClick={() => onPlay(section.tracks[0], section.tracks)}
              disabled={!ready}
              className="rounded-sm border border-accent bg-accent/10 px-4 py-2 text-xs font-bold tracking-widest text-accent uppercase transition-colors hover:bg-accent hover:text-on-accent disabled:opacity-50"
            >
              ▶ ./reproducir_todo.sh
            </button>
            <span className="text-[11px] text-fg-muted">Daft Punk · Moroder · Todd Terje · Lindstrøm… y sus vecinos</span>
          </div>
        </header>

        <RecommendationRow
          section={{ ...section, title: '~/cybermint/pistas' }}
          queue={queue}
          currentId={currentId}
          isPlaying={isPlaying}
          onPlay={onPlay}
          onSeeMore={onSeeMore}
        />
      </main>
    </div>
  )
}
