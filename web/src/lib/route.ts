import { useSyncExternalStore } from 'react'

const subscribe = (cb: () => void) => {
  window.addEventListener('hashchange', cb)
  return () => window.removeEventListener('hashchange', cb)
}
/** '' on the landing page, otherwise the page and what follows it: `learn/01-qubits`, `walkthrough`. */
const read = () => window.location.hash.match(/^#\/((?:learn|walkthrough)(?:\/.*)?)$/)?.[1] ?? ''

export const useRoute = () => useSyncExternalStore(subscribe, read, () => '')
export const pageOf = (route: string) => route.split('/')[0]
export const pathOf = (route: string) => route.split('/').slice(1).join('/')
