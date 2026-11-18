import { createContext, useContext } from 'react'
import { read } from '../lib/storage'

const DEFAULTS = { theme: 'menta', hue: 150, surpriseBase: 'light', showVideo: true, transparency: true }

export function loadPreferences() {
  // `vinyl` era un ajuste de versiones anteriores: se descarta.
  const { vinyl: _vinyl, ...saved } = read('prefs') ?? {}
  // El tema "Celeste Glaciar" se sustituyó por "Neón Medio".
  if (saved.theme === 'glaciar') saved.theme = 'neon'
  return { ...DEFAULTS, ...saved }
}

export const PreferencesContext = createContext(null)

// { prefs, theme, set(patch), surprise() }: ajustes de apariencia de toda la app.
export default function usePreferences() {
  return useContext(PreferencesContext)
}
