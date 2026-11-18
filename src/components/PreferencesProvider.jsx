import { useCallback, useEffect, useMemo, useState } from 'react'
import { PreferencesContext } from '../hooks/usePreferences'
import { write } from '../lib/storage'
import { applyTheme, resolveTheme, surpriseBaseFor } from '../lib/themes'

// Guarda los ajustes en localStorage y aplica el tema en <html>.
export default function PreferencesProvider({ initial, children }) {
  const [prefs, setPrefs] = useState(initial)

  useEffect(() => {
    write('prefs', prefs)
    applyTheme(resolveTheme(prefs), { transparency: prefs.transparency })
  }, [prefs])

  const set = useCallback((patch) => setPrefs((p) => ({ ...p, ...patch })), [])
  // "Sorpresa": tono nuevo (al menos 40° distinto del anterior) que respeta si
  // el tema actual es claro u oscuro.
  const surprise = useCallback(
    () =>
      setPrefs((p) => ({
        ...p,
        theme: 'surprise',
        surpriseBase: surpriseBaseFor(p),
        hue: (p.hue + 40 + Math.floor(Math.random() * 280)) % 360,
      })),
    [],
  )

  const value = useMemo(() => ({ prefs, theme: resolveTheme(prefs), set, surprise }), [prefs, set, surprise])
  return <PreferencesContext.Provider value={value}>{children}</PreferencesContext.Provider>
}
