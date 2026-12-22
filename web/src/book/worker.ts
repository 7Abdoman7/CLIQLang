// CLIQ runs here, off the page's thread, so a circuit that loops for ever can be stopped.
type Cliq = {
  run: (src: string, o: { seed: number; shots: number }) => unknown
  check?: (src: string) => unknown
}

let cliq: Promise<Cliq> | null = null

self.onmessage = async (e: MessageEvent<{ base: string; kind: 'run' | 'check'; src: string; seed: number }>) => {
  const { base, kind, src, seed } = e.data
  try {
    // the module the playground ships; it is built by the Pages workflow, not by this bundle
    cliq ??= import(/* @vite-ignore */ `${base}cliq.js`).then((m) => m.load(`${base}cliq.wasm`))
    const c = await cliq
    self.postMessage({ ready: true })
    if (kind === 'check') {
      if (!c.check) throw new Error('this copy of the simulator cannot grade yet')
      self.postMessage({ result: c.check(src) })
    } else {
      self.postMessage({ result: c.run(src, { seed, shots: 1000 }) })
    }
  } catch (err) {
    cliq = null
    self.postMessage({ failed: String(err instanceof Error ? err.message : err) })
  }
}
