import { useState } from 'react'
import { isYoutubeConfigured } from '../../lib/youtube'
import { localStorageBytes, STORAGE_LIMIT_BYTES, UNITS, useYoutubeUsage } from '../../lib/usage'

function tone(ratio) {
  if (ratio >= 0.9) return { bar: 'bg-danger', text: 'text-danger' }
  if (ratio >= 0.7) return { bar: 'bg-warn', text: 'text-warn' }
  return { bar: 'bg-accent', text: 'text-fg-soft' }
}

function Bar({ label, value, detail, ratio }) {
  const t = tone(ratio)
  const pct = Math.min(100, Math.round(ratio * 100))
  return (
    <div>
      <div className="flex items-baseline justify-between gap-3 text-sm">
        <span className="font-medium text-fg">{label}</span>
        <span className={`font-mono text-xs tabular-nums ${t.text}`}>{value}</span>
      </div>
      <div
        role="meter"
        aria-label={label}
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={pct}
        className="mt-1.5 h-2 overflow-hidden rounded-full bg-fg/10"
      >
        <div className={`h-full rounded-full transition-[width] duration-500 ${t.bar}`} style={{ width: `${pct}%` }} />
      </div>
      <p className="mt-1 text-xs text-fg-muted">{detail}</p>
    </div>
  )
}

const formatTime = (d) => d.toLocaleTimeString('es', { hour: '2-digit', minute: '2-digit' })
const formatMB = (bytes) => `${(bytes / 1024 / 1024).toFixed(2)} MB`

// Consumo frente a los límites reales de la app: la cuota diaria de YouTube
// (lo que de verdad se puede agotar) y el espacio en localStorage.
export default function UsageMeter() {
  const yt = useYoutubeUsage()
  // localStorage no avisa de cambios: se mide al abrir esta pantalla.
  const [storage] = useState(localStorageBytes)
  const left = Math.max(0, yt.limit - yt.used)
  const searchesLeft = Math.floor(left / UNITS.search)

  return (
    <section aria-labelledby="usage-heading" className="mt-8 rounded-xl border border-line p-4">
      <h2 id="usage-heading" className="font-mono text-xs font-bold tracking-widest text-fg-muted uppercase">
        Consumo de hoy
      </h2>
      <div className="mt-3 space-y-4">
        {isYoutubeConfigured ? (
          <Bar
            label="Cuota de YouTube"
            value={`${yt.used.toLocaleString('es')} / ${yt.limit.toLocaleString('es')} unidades`}
            ratio={yt.used / yt.limit}
            detail={
              left === 0
                ? `Agotada: la música nueva no sonará hasta las ${formatTime(yt.resetAt)}. Lo ya escuchado sigue funcionando.`
                : `Quedan ≈ ${searchesLeft} canciones nuevas (cada búsqueda gasta ${UNITS.search}; repetir canciones no gasta). Se reinicia a las ${formatTime(yt.resetAt)}.`
            }
          />
        ) : (
          <p className="text-sm text-fg-muted">Sin clave de YouTube configurada: no hay cuota que gastar.</p>
        )}
        <Bar
          label="Almacenamiento local"
          value={`${formatMB(storage)} / ${formatMB(STORAGE_LIMIT_BYTES)}`}
          ratio={storage / STORAGE_LIMIT_BYTES}
          detail="Biblioteca, gustos y cachés (búsquedas, listas, letras). Las cachés se renuevan solas."
        />
      </div>
      <p className="mt-3 text-[11px] leading-relaxed text-fg-muted">
        Cuenta solo lo que gasta esta app en este equipo. Si usas la misma clave de YouTube en otro sitio, el total real
        puede ser mayor.
      </p>
    </section>
  )
}
