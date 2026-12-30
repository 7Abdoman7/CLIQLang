import { LINKS } from '@/lib/links'
import type { CoreCall } from './worker'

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
    worker.postMessage({ base: base(), kind, src, seed })
  })
  return { done, stop: () => stop() }
}

const base = () => new URL(LINKS.playground, document.baseURI).href

/** What the circuit builder asks CLIQ: one worker that stays, since it asks at every change. */
export function openCore() {
  let worker: Worker | null = null
  let next = 0
  const waiting = new Map<number, (answer: { result?: unknown; failed?: string }) => void>()
  const close = (failed = 'closed') => {
    worker?.terminate()
    worker = null
    for (const done of waiting.values()) done({ failed })
    waiting.clear()
  }
  const call = <T,>(fn: CoreCall, ...args: unknown[]) => new Promise<T>((resolve, reject) => {
    if (!worker) {
      worker = new Worker(new URL('./worker.ts', import.meta.url), { type: 'module' })
      worker.onmessage = (e) => waiting.get(e.data.id)?.(e.data)
      worker.onerror = () => close('it would not start')
    }
    const id = ++next
    const timer = window.setTimeout(() => close('no answer after 20 seconds'), LIMIT_MS)
    waiting.set(id, ({ result, failed }) => {
      clearTimeout(timer)
      waiting.delete(id)
      if (failed) reject(new Error(`The circuit builder could not load CLIQ (${failed}). Typing still works.`))
      else resolve(result as T)
    })
    worker.postMessage({ base: base(), kind: 'call', id, fn, args })
  })
  return { call, close: () => close() }
}
