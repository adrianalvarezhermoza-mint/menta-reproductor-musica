// Pestañas simples (botones con aria-pressed): sin librerías ni estado propio.
export default function Tabs({ tabs, value, onChange, className = '' }) {
  return (
    <div role="group" className={`flex gap-1 ${className}`}>
      {tabs.map(({ id, label, count }) => (
        <button
          key={id}
          type="button"
          onClick={() => onChange(id)}
          aria-pressed={value === id}
          className={`rounded-full px-4 py-1.5 text-sm font-medium transition-colors ${
            value === id ? 'bg-accent text-on-accent' : 'text-fg-soft hover:bg-fg/[0.06] hover:text-fg'
          }`}
        >
          {label}
          {count > 0 && <span className="ml-1.5 text-xs opacity-75 tabular-nums">{count}</span>}
        </button>
      ))}
    </div>
  )
}
