// localStorage puede no existir o lanzar (modo privado, cuota llena): todas las
// lecturas y escrituras pasan por aquí y fallan en silencio.
const PREFIX = 'menta:'

export function read(key) {
  try {
    const raw = localStorage.getItem(PREFIX + key)
    return raw ? JSON.parse(raw) : null
  } catch {
    return null
  }
}

export function write(key, value) {
  try {
    localStorage.setItem(PREFIX + key, JSON.stringify(value))
  } catch {
    // Sin persistencia: la app sigue funcionando, solo sin caché.
  }
}

export function remove(key) {
  try {
    localStorage.removeItem(PREFIX + key)
  } catch {
    // Nada que hacer.
  }
}

export function readCached(key) {
  const entry = read(`cache:${key}`)
  if (!entry || entry.exp < Date.now()) return undefined
  return entry.v
}

export function writeCached(key, value, ttlMs) {
  write(`cache:${key}`, { v: value, exp: Date.now() + ttlMs })
}

const inflight = new Map()

// Memoiza una función asíncrona en localStorage con caducidad. Las llamadas
// simultáneas con la misma clave comparten una sola petición. `shouldStore`
// permite no guardar resultados inútiles (p. ej. una lista vacía).
export function cached(key, ttlMs, fn, shouldStore = () => true) {
  const hit = readCached(key)
  if (hit !== undefined) return Promise.resolve(hit)
  if (inflight.has(key)) return inflight.get(key)

  const promise = Promise.resolve()
    .then(fn)
    .then((value) => {
      if (shouldStore(value)) writeCached(key, value, ttlMs)
      return value
    })
    .finally(() => inflight.delete(key))
  inflight.set(key, promise)
  return promise
}

// Borra las entradas de caché cuyas claves empiezan por alguno de los prefijos.
export function clearCache(prefixes = ['']) {
  try {
    for (const k of Object.keys(localStorage)) {
      if (prefixes.some((p) => k.startsWith(`${PREFIX}cache:${p}`))) localStorage.removeItem(k)
    }
  } catch {
    // Nada que hacer.
  }
}
