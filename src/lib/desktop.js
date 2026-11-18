import { isTauri } from '@tauri-apps/api/core'

// true dentro de la app de escritorio, false en el navegador.
export const isDesktop = isTauri()

// La API de ventanas se importa bajo demanda: en el navegador nunca se descarga.
export async function currentWindow() {
  const { getCurrentWindow } = await import('@tauri-apps/api/window')
  return getCurrentWindow()
}
