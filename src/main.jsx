import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import '@fontsource/righteous/latin-400.css'
import './index.css'
import App from './App.jsx'
import PreferencesProvider from './components/PreferencesProvider'
import { loadPreferences } from './hooks/usePreferences'
import { isDesktop } from './lib/desktop'
import { applyTheme, resolveTheme } from './lib/themes'

// Activa los estilos de ventana transparente solo en la app de escritorio.
if (isDesktop) document.documentElement.classList.add('tauri')

// El tema se aplica antes del primer render para que no parpadee.
const prefs = loadPreferences()
applyTheme(resolveTheme(prefs), { transparency: prefs.transparency })

createRoot(document.getElementById('root')).render(
  <StrictMode>
    <PreferencesProvider initial={prefs}>
      <App />
    </PreferencesProvider>
  </StrictMode>,
)
