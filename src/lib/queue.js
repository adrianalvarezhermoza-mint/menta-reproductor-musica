// Cola mínima con límite de concurrencia y separación entre peticiones, para no
// superar los límites de Last.fm (~5 req/s) ni de Deezer (50 cada 5 s).
export function createQueue({ concurrency, minIntervalMs = 0 }) {
  const pending = []
  let active = 0
  let lastStart = 0

  function pump() {
    if (active >= concurrency || pending.length === 0) return
    const wait = lastStart + minIntervalMs - Date.now()
    if (wait > 0) {
      setTimeout(pump, wait)
      return
    }
    const { fn, resolve, reject } = pending.shift()
    active++
    lastStart = Date.now()
    Promise.resolve()
      .then(fn)
      .then(resolve, reject)
      .finally(() => {
        active--
        pump()
      })
    pump()
  }

  return (fn) =>
    new Promise((resolve, reject) => {
      pending.push({ fn, resolve, reject })
      pump()
    })
}

export const sleep = (ms) => new Promise((r) => setTimeout(r, ms))
