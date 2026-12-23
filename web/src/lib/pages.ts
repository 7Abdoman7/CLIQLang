// The pages that load when they are needed, or a moment earlier: when the pointer reaches their tab.
import { lazy, type ComponentType } from 'react'

type Page = ComponentType<{ path: string }>
const load: Record<string, () => Promise<{ default: Page }>> = {
  learn: () => import('@/book/Book'),
  walkthrough: () => import('@/walkthrough/Walkthrough'),
}
const waiting: Record<string, Page> = { learn: lazy(load.learn), walkthrough: lazy(load.walkthrough) }
const ready: Record<string, Page> = {}

/** Takes a page name or its link. Never fails: if the network does, the page itself will say so. */
export const preload = async (link = '') => {
  const page = link.replace('#/', '')
  if (!load[page] || ready[page]) return
  try { ready[page] = (await load[page]()).default } catch { /* tried again when the page is drawn */ }
}
/** The page itself once it has loaded: `lazy` would show its fallback for a moment even then. */
const chosen: Record<string, Page> = {}
export const pageFor = (page: string) => (chosen[page] ??= ready[page] ?? waiting[page])
