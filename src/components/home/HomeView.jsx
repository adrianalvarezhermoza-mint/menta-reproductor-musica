import { DiceIcon, SparkIcon } from '../ui/Icons'
import RecommendationRow from './RecommendationRow'


export default function HomeView({
  sections,
  queue,
  currentId,
  isPlaying,
  onPlay,
  onRefresh,
  onChaos,
  onBreakRoutine,
  onSeeMore,
  chaos,
  footer,
  error,
}) {
  const busy = sections.some((s) => s.status === 'loading')
  const diving = chaos?.status === 'loading'

  return (
    <main className="glass scroll-thin min-w-0 flex-1 overflow-y-auto px-3 py-6 sm:px-6">
      <header className="mb-8 px-2.5">
        <div className="flex flex-wrap items-end justify-between gap-4">
          <div>
            <h1 className="font-display text-4xl leading-none tracking-wide text-fg sm:text-5xl">Buenas hermanooooo!</h1>
          </div>
          <div className="flex flex-wrap items-center gap-2">
            {onBreakRoutine && (
              <button
                type="button"
                onClick={onBreakRoutine}
                title="Abre TERMINAL SUDO CYBERMINT: synth-disco y nu-disco retrofuturista"
                className="terminal-glow rounded-full border border-[#39ff6a] bg-[#020c05] px-4 py-2 font-mono text-sm font-bold text-[#7dffa0] shadow-[0_0_16px_-4px_rgb(57_255_106/0.7)] transition-transform hover:scale-[1.03] active:scale-[0.97]"
              >
                &gt; Salir de la rutina
              </button>
            )}
            {onChaos && (
              <button
                type="button"
                onClick={onChaos}
                disabled={diving}
                title="Anti-algoritmo: reproduce al instante una tanda aleatoria de Cápsula Anónima (artistas con pocos oyentes)"
                className="group flex items-center gap-2 rounded-full bg-fg px-4 py-2 text-sm font-semibold text-canvas shadow-md shadow-black/15 transition-transform hover:-rotate-1 hover:scale-[1.03] active:scale-[0.97] disabled:opacity-60"
              >
                <DiceIcon
                  className={`size-4 transition-transform ${diving ? 'animate-spin' : 'group-hover:rotate-45'}`}
                />
                {diving ? 'Saliendo de la burbuja…' : 'Botón del Caos'}
              </button>
            )}
            {onRefresh && (
              <button
                type="button"
                onClick={onRefresh}
                disabled={busy}
                className="flex items-center gap-2 rounded-full border border-accent/20 px-4 py-2 text-sm font-medium text-fg transition-colors hover:bg-accent/10 disabled:opacity-50"
              >
                <SparkIcon className={`size-4 ${busy ? 'animate-spin' : ''}`} />
                {busy ? 'Buscando…' : 'Nuevas recomendaciones'}
              </button>
            )}
          </div>
        </div>
        {chaos?.status === 'done' && (
          <p className="mt-3 text-sm text-fg-muted" aria-live="polite">
            <span className="font-medium text-fg">Cápsula Anónima:</span> sonando {chaos.title} de {chaos.artist}
          </p>
        )}
        {chaos?.status === 'error' && (
          <p className="mt-3 text-sm text-danger" role="alert">
            {chaos.error}
          </p>
        )}
      </header>

      {error && (
        <p
          role="alert"
          className="mx-2.5 mb-8 rounded-xl border border-rose-500/25 bg-rose-500/[0.06] px-4 py-3 text-sm text-danger"
        >
          {error}
        </p>
      )}

      <div className="space-y-10">
        {sections.map((section) => (
          <RecommendationRow
            key={section.id}
            section={section}
            queue={queue}
            currentId={currentId}
            isPlaying={isPlaying}
            onPlay={onPlay}
            onSeeMore={onSeeMore}
          />
        ))}
        {footer}
      </div>
    </main>
  )
}
