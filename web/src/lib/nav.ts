// What the navigation bar, the phone menu and the command palette list.
// `id` is a section of the landing page, `href` a page of its own; `section` is the part of the landing page
// that introduces that page. `star` marks the tab we most want you to press.
export type NavItem = { label: string; id?: string; href?: string; section?: string; star?: boolean; hint?: string }

// pages that only exist once their file does
const has = (files: Record<string, unknown>) => Object.keys(files).length > 0
const book = has(import.meta.glob('../book/Book.tsx'))
const walkthrough = has(import.meta.glob('../walkthrough/Walkthrough.tsx'))
const about = has(import.meta.glob('../sections/About.tsx'))

export const navItems: NavItem[] = [
  { id: 'demo', label: 'Demo', hint: 'Two qubits, one opinion' },
  ...(book ? [{ href: '#/learn', section: 'guide', star: true, label: 'Guide book', hint: 'From one qubit to VQE' }] : []),
  ...(walkthrough ? [{ href: '#/walkthrough', label: 'Walkthrough', hint: 'Every command, explained' }] : []),
  { id: 'why', label: 'Why CLIQ', hint: 'But wait, there is more' },
  { id: 'speed', label: 'Speed', hint: 'Receipts' },
  { id: 'playground', label: 'Playground', hint: 'We dare you' },
  ...(about ? [{ id: 'about', label: 'About', hint: 'The human' }] : []),
  { id: 'install', label: 'Install', hint: 'Close the deal' },
]

export const keyOf = (i: NavItem) => i.id ?? i.href!
/** The tab that `hash` belongs to. */
export const tabOfHash = (hash: string) =>
  navItems.find((i) => (i.href ? hash === i.href || hash.startsWith(`${i.href}/`) : hash === `#${i.id}`))
/** Where a tab sits in the bar; the pages slide in the same direction as the highlight. */
export const placeOf = (key: string) => navItems.findIndex((i) => keyOf(i) === key)
/** The tab the bar highlights now. Written by the bar only. */
export const currentTab = { key: '' }
