import { useSyncExternalStore } from 'react'

const subscribe = (cb: () => void) => {
  window.addEventListener('hashchange', cb)
  return () => window.removeEventListener('hashchange', cb)
}
/** `null` on the landing page, otherwise what follows `#/learn/` ('' for the first lesson). */
const read = () => window.location.hash.match(/^#\/learn(?:\/(.*))?$/)?.slice(1).join('') ?? null

export const useLearnRoute = () => useSyncExternalStore(subscribe, read, () => null)
