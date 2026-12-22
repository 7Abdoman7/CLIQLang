// What the navigation bar, the phone menu and the command palette list.
export type NavItem = { label: string; id?: string; href?: string; hint?: string }

// pages that only exist once their file does
const has = (files: Record<string, unknown>) => Object.keys(files).length > 0
const book = has(import.meta.glob('../book/Book.tsx'))
const about = has(import.meta.glob('../sections/About.tsx'))

export const navItems: NavItem[] = [
  { id: 'demo', label: 'Demo', hint: 'Two qubits, one opinion' },
  { id: 'why', label: 'Why CLIQ', hint: 'But wait, there is more' },
  { id: 'speed', label: 'Speed', hint: 'Receipts' },
  { id: 'playground', label: 'Playground', hint: 'We dare you' },
  ...(book ? [{ href: '#/learn', label: 'Guide book', hint: 'From one qubit to VQE' }] : []),
  ...(about ? [{ id: 'about', label: 'About', hint: 'The human' }] : []),
  { id: 'install', label: 'Install', hint: 'Close the deal' },
]
