// One switch for the page's background motion: the visitor's "pause" button, on top of the system's
// reduced-motion setting. Remembered between visits.
import { useSyncExternalStore } from 'react'

const KEY = 'cliq-calm'
const query = '(prefers-reduced-motion: reduce)'
const listeners = new Set<() => void>()

const stored = () => {
  try { return localStorage.getItem(KEY) === '1' } catch { return false }
}
let calm = stored()
const apply = () => document.documentElement.classList.toggle('calm', calm)
apply()

export const systemReduced = () => window.matchMedia(query).matches
export const isStill = () => calm || systemReduced()

export function setCalm(on: boolean) {
  calm = on
  try { localStorage.setItem(KEY, on ? '1' : '0') } catch { /* private mode: lasts for this visit */ }
  apply()
  listeners.forEach((l) => l())
}

const subscribe = (cb: () => void) => {
  const m = window.matchMedia(query)
  listeners.add(cb)
  m.addEventListener('change', cb)
  return () => { listeners.delete(cb); m.removeEventListener('change', cb) }
}
export const useCalm = () => useSyncExternalStore(subscribe, () => calm, () => false)
export const useStill = () => useSyncExternalStore(subscribe, isStill, () => false)

/** Tells the background to collapse to a point and burst back, as a measurement does in the cartoons. */
export const collapseField = () => window.dispatchEvent(new Event('cliq:collapse'))
