// Temas = juegos de variables CSS aplicados en <html>. Cambiar de tema no
// repinta React: el navegador solo recalcula estilos.

const LIGHT_COMMON = {
  fg: '#1f2937',
  'fg-soft': '#374151',
  'on-accent': '#ffffff',
  danger: '#be123c',
  warn: '#92400e',
  panel: 'rgb(255 255 255 / 0.4)',
  'panel-border': 'rgb(255 255 255 / 0.7)',
  surface: 'rgb(255 255 255 / 0.88)',
  line: 'rgb(31 41 55 / 0.09)',
  scheme: 'light',
}

export const THEMES = {
  menta: {
    label: 'Claro Menta',
    swatch: ['#e6fffa', '#a7f3d0'],
    vars: {
      ...LIGHT_COMMON,
      'fg-muted': '#556070',
      accent: '#047857',
      'accent-soft': '#a7f3d0',
      'accent-wash': '#d1fae5',
      canvas: '#e6fffa',
      'bg-a': 'rgb(167 243 208 / 0.75)',
      'bg-b': 'rgb(153 246 228 / 0.6)',
      'root-bg': 'rgb(230 255 250 / 0.82)',
    },
  },
  dark: {
    label: 'Oscuro Premium',
    swatch: ['#0a0e0d', '#a7f3d0'],
    vars: {
      fg: '#ecfdf5',
      'fg-soft': '#b4c2bc',
      'fg-muted': '#8a9a94',
      accent: '#a7f3d0',
      'accent-soft': '#1f4d3d',
      'accent-wash': '#19211e',
      'on-accent': '#0a0e0d',
      canvas: '#0a0e0d',
      danger: '#fda4af',
      warn: '#fcd34d',
      panel: 'rgb(0 0 0 / 0.4)',
      'panel-border': 'rgb(255 255 255 / 0.06)',
      surface: 'rgb(17 23 21 / 0.94)',
      line: 'rgb(255 255 255 / 0.08)',
      'bg-a': 'rgb(167 243 208 / 0.10)',
      'bg-b': 'rgb(110 231 183 / 0.07)',
      'root-bg': 'rgb(10 14 13 / 0.88)',
      scheme: 'dark',
    },
  },
  neon: {
    label: 'Neón Medio',
    base: 'mid',
    swatch: ['#2f4458', '#2fdcf3'],
    vars: {
      fg: '#f1f5f9',
      'fg-soft': '#dbe3ec',
      'fg-muted': '#c3cfdd',
      accent: '#2fdcf3',
      'accent-soft': '#0e7490',
      'accent-wash': '#24384a',
      'on-accent': '#04121c',
      canvas: '#2f4458',
      danger: '#fda4af',
      warn: '#fcd34d',
      panel: 'rgb(148 163 184 / 0.16)',
      'panel-border': 'rgb(148 163 184 / 0.22)',
      surface: 'rgb(36 53 70 / 0.96)',
      line: 'rgb(241 245 249 / 0.1)',
      'bg-a': 'rgb(14 165 233 / 0.35)',
      'bg-b': 'rgb(6 182 212 / 0.28)',
      'root-bg': 'rgb(47 68 88 / 0.92)',
      scheme: 'dark',
    },
  },
}

// Sorpresa clara: paleta pastel a partir de un tono (0–360). El acento se
// mantiene oscuro para conservar el contraste de lectura sobre el fondo claro.
function lightSurprise(h) {
  const h2 = (h + 40) % 360
  return {
    label: 'Sorpresa clara',
    swatch: [`hsl(${h} 90% 96%)`, `hsl(${h} 75% 80%)`],
    glow: `hsl(${(h + 180) % 360} 85% 62%)`,
    vars: {
      ...LIGHT_COMMON,
      'fg-muted': `hsl(${h} 14% 35%)`,
      accent: `hsl(${h} 70% 27%)`,
      'accent-soft': `hsl(${h} 75% 82%)`,
      'accent-wash': `hsl(${h} 80% 91%)`,
      canvas: `hsl(${h} 90% 96%)`,
      'bg-a': `hsl(${h} 80% 82% / 0.8)`,
      'bg-b': `hsl(${h2} 80% 85% / 0.6)`,
      'root-bg': `hsl(${h} 90% 96% / 0.82)`,
      'glow-mix': '58%',
    },
  }
}

// Sorpresa oscura: fondo casi negro teñido del tono (estilo neón/cyberpunk/OLED)
// y acento neón luminoso. El fondo de la ventana se mantiene casi opaco.
function darkSurprise(h) {
  const h2 = (h + 60) % 360
  return {
    label: 'Sorpresa oscura',
    swatch: [`hsl(${h} 40% 7%)`, `hsl(${h} 95% 66%)`],
    glow: `hsl(${h2} 100% 60%)`,
    vars: {
      fg: `hsl(${h} 30% 95%)`,
      'fg-soft': `hsl(${h} 15% 80%)`,
      'fg-muted': `hsl(${h} 12% 64%)`,
      accent: `hsl(${h} 95% 70%)`,
      'accent-soft': `hsl(${h} 55% 24%)`,
      'accent-wash': `hsl(${h} 35% 13%)`,
      'on-accent': `hsl(${h} 40% 7%)`,
      canvas: `hsl(${h} 40% 6%)`,
      danger: '#fda4af',
      warn: '#fcd34d',
      panel: 'rgb(0 0 0 / 0.45)',
      'panel-border': `hsl(${h} 90% 70% / 0.10)`,
      surface: `hsl(${h} 35% 9% / 0.96)`,
      line: 'rgb(255 255 255 / 0.08)',
      'bg-a': `hsl(${h} 95% 55% / 0.16)`,
      'bg-b': `hsl(${h2} 95% 55% / 0.11)`,
      'root-bg': `hsl(${h} 40% 6% / 0.95)`,
      'glow-mix': '55%',
      scheme: 'dark',
    },
  }
}

// --- Contraste calculado (WCAG) para la sorpresa de tono medio -------------

function hslToRgb(h, s, l) {
  s /= 100
  l /= 100
  const k = (n) => (n + h / 30) % 12
  const a = s * Math.min(l, 1 - l)
  return [0, 8, 4].map((n) => l - a * Math.max(-1, Math.min(k(n) - 3, 9 - k(n), 1)))
}

function luminance([r, g, b]) {
  const f = (v) => (v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4)
  return 0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b)
}

const contrast = (a, b) => {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x)
  return (hi + 0.05) / (lo + 0.05)
}

// Luminosidad mínima del acento para que se lea (≥ 4,6:1) sobre el fondo:
// los azules y violetas necesitan más luz que los amarillos o los rojos.
function readableLightness(h, background) {
  for (let l = 60; l <= 92; l += 2) {
    if (contrast(hslToRgb(h, 90, l), background) >= 4.6) return l
  }
  return 92
}

// Sorpresa de tono medio (desde Neón Medio): fondo pizarra teñido del tono,
// ni oscuro ni pastel, con acento eléctrico.
function midSurprise(h) {
  const h2 = (h + 50) % 360
  // Fondo efectivo de los paneles: el lienzo con el velo translúcido encima.
  const canvas = hslToRgb(h, 28, 24)
  const veil = hslToRgb(h, 20, 70)
  const panelBg = canvas.map((c, i) => c * 0.84 + veil[i] * 0.16)
  const accentL = readableLightness(h, panelBg)
  return {
    label: 'Sorpresa media',
    swatch: [`hsl(${h} 28% 24%)`, `hsl(${h} 90% ${accentL}%)`],
    glow: `hsl(${h2} 100% 62%)`,
    vars: {
      fg: `hsl(${h} 30% 96%)`,
      'fg-soft': `hsl(${h} 20% 89%)`,
      'fg-muted': `hsl(${h} 18% 84%)`,
      accent: `hsl(${h} 90% ${accentL}%)`,
      'accent-soft': `hsl(${h} 70% 30%)`,
      'accent-wash': `hsl(${h} 26% 20%)`,
      'on-accent': `hsl(${h} 50% 8%)`,
      canvas: `hsl(${h} 28% 24%)`,
      danger: '#fda4af',
      warn: '#fcd34d',
      panel: `hsl(${h} 20% 70% / 0.16)`,
      'panel-border': `hsl(${h} 20% 70% / 0.22)`,
      surface: `hsl(${h} 28% 18% / 0.96)`,
      line: 'rgb(255 255 255 / 0.1)',
      'bg-a': `hsl(${h} 95% 55% / 0.32)`,
      'bg-b': `hsl(${h2} 95% 55% / 0.24)`,
      'root-bg': `hsl(${h} 28% 24% / 0.92)`,
      'glow-mix': '55%',
      scheme: 'dark',
    },
  }
}

export function surpriseTheme(h, base = 'light') {
  if (base === 'dark') return darkSurprise(h)
  if (base === 'mid') return midSurprise(h)
  return lightSurprise(h)
}

// La sorpresa conserva el "tipo" del tema actual: oscura desde el oscuro,
// de tono medio desde Neón Medio y pastel desde el claro (y repite el tipo de
// la sorpresa anterior si ya estás en una).
export function surpriseBaseFor(prefs) {
  if (prefs.theme === 'surprise') return prefs.surpriseBase
  const theme = THEMES[prefs.theme]
  return theme?.base ?? (theme?.vars.scheme === 'dark' ? 'dark' : 'light')
}

export function resolveTheme(prefs) {
  return prefs.theme === 'surprise'
    ? surpriseTheme(prefs.hue, prefs.surpriseBase)
    : (THEMES[prefs.theme] ?? THEMES.menta)
}

const COLOR_KEYS = new Set(['bg-a', 'bg-b', 'root-bg', 'glow-mix', 'scheme'])

// Modo sólido (transparencia desactivada): paneles, superficies y fondo de la
// ventana pasan a colores planos y opacos derivados del propio tema.
function solidVars(vars) {
  const { canvas, fg } = vars
  return {
    ...vars,
    panel: `color-mix(in srgb, ${fg} 5%, ${canvas})`,
    'panel-border': `color-mix(in srgb, ${fg} 10%, ${canvas})`,
    surface: `color-mix(in srgb, ${fg} 3%, ${canvas})`,
    'bg-a': 'transparent',
    'bg-b': 'transparent',
    'root-bg': canvas,
  }
}

export function applyTheme(theme, { transparency = true } = {}) {
  const root = document.documentElement
  root.style.removeProperty('--glow-mix')
  root.classList.toggle('solid', !transparency)
  const vars = transparency ? theme.vars : solidVars(theme.vars)
  for (const [key, value] of Object.entries(vars)) {
    if (key === 'scheme') root.style.colorScheme = value
    else root.style.setProperty(COLOR_KEYS.has(key) ? `--${key}` : `--color-${key}`, value)
  }
}
