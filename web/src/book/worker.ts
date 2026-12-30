// CLIQ runs here, off the page's thread, so a circuit that loops for ever can be stopped.
type Cliq = {
  diagram: (src: string) => unknown
  diagramEdit: (src: string, edit: unknown) => unknown
  diagramPrefix: (src: string, steps: number) => unknown
  palette: () => unknown
  run: (src: string, o: { seed: number; shots: number }) => unknown
  check?: (src: string) => unknown
}

export type CoreCall = 'diagram' | 'diagramEdit' | 'diagramPrefix' | 'palette'
type Job = { base: string } & ({ kind: 'run' | 'check'; src: string; seed: number } | { kind: 'call'; id: number; fn: CoreCall; args: unknown[] })

let cliq: Promise<Cliq> | null = null

self.onmessage = async (e: MessageEvent<Job>) => {
  const job = e.data
  const { base } = job
  try {
    // the module the playground ships; it is built by the Pages workflow, not by this bundle
    cliq ??= import(/* @vite-ignore */ `${base}cliq.js`).then((m) => m.load(`${base}cliq.wasm`))
    const c = await cliq
    // the circuit builder's questions: this worker stays for them
    if (job.kind === 'call') {
      self.postMessage({ id: job.id, result: (c[job.fn] as (...a: unknown[]) => unknown)(...job.args) })
      return
    }
    const { kind, src, seed } = job
    self.postMessage({ ready: true })
    if (kind === 'check') {
      if (!c.check) throw new Error('this copy of the simulator cannot grade yet')
      self.postMessage({ result: c.check(src) })
    } else {
      self.postMessage({ result: c.run(src, { seed, shots: 1000 }) })
    }
  } catch (err) {
    cliq = null
    self.postMessage({ id: job.kind === 'call' ? job.id : undefined, failed: String(err instanceof Error ? err.message : err) })
  }
}
