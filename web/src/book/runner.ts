import { LINKS } from '@/lib/links'

export type RunResult = {
  ok: boolean
  error?: string
  qubits: number
  states: { bits: string; p: number }[]
  states_total: number
  counts: Record<string, number>
}
export type CheckResult = { error?: string; id: string; title: string; passed: boolean; message: string; hints: string[] }

const LIMIT_MS = 20_000

/** One worker per job: simple, and stopping a runaway circuit is just `terminate()`. */
export function simulate<T extends 'run' | 'check'>(kind: T, src: string, seed: number) {
  const worker = new Worker(new URL('./worker.ts', import.meta.url), { type: 'module' })
  let stop = () => {}
  const done = new Promise<T extends 'run' ? RunResult : CheckResult>((resolve, reject) => {
    let timer = 0
    const end = () => { clearTimeout(timer); worker.terminate() }
    stop = () => { end(); reject(new Error('Stopped. The universe thanks you.')) }
    timer = window.setTimeout(() => { end(); reject(new Error('Still not finished after 20 seconds, so we pulled the plug.')) }, LIMIT_MS)
    worker.onmessage = (e) => {
      if (e.data.ready) return
      end()
      if (e.data.failed) reject(new Error(`The simulator would not load or crashed (${e.data.failed}). The terminal still works.`))
      else resolve(e.data.result)
    }
    worker.onerror = () => { end(); reject(new Error('The simulator would not start in this browser. The terminal still works.')) }
    worker.postMessage({ base: new URL(LINKS.playground, document.baseURI).href, kind, src, seed })
  })
  return { done, stop: () => stop() }
}
