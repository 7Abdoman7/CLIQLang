import { useEffect, useMemo, useRef, useState } from 'react'
import { BookOpen, Copy, CornerDownLeft, ExternalLink, Hash, Minimize2, Pause, Play } from 'lucide-react'
import { LINKS } from '@/lib/links'
import { navItems } from '@/lib/nav'
import { collapseField, setCalm, useCalm, systemReduced } from '@/lib/motion'
import { lockScroll, scrollToId } from '@/lib/smoothScroll'

type Item = { label: string; hint?: string; icon: React.ReactNode; run: () => void; words?: string }

export function CommandPalette({ open, onClose }: { open: boolean; onClose: () => void }) {
  const dialog = useRef<HTMLDialogElement>(null)
  const list = useRef<HTMLUListElement>(null)
  const [q, setQ] = useState('')
  const [at, setAt] = useState(0)
  const calm = useCalm()

  const items = useMemo<Item[]>(() => {
    const out = (href: string) => () => { window.open(href, '_blank', 'noopener') }
    return [
      ...navItems.map((i) => ({
        label: i.label, hint: i.hint, icon: i.href ? <BookOpen size={15} /> : <Hash size={15} />,
        run: () => (i.id ? scrollToId(i.id) : void (location.hash = i.href!)), words: 'go section page',
      })),
      { label: 'Questions', hint: 'Some of them even asked', icon: <Hash size={15} />, run: () => scrollToId('faq'), words: 'faq help' },
      { label: 'Support me', hint: 'Coffee, mostly', icon: <Hash size={15} />, run: () => scrollToId('support'), words: 'paypal donate sponsor coffee' },
      { label: 'Copy pip install cliq-lang', hint: 'To the clipboard', icon: <Copy size={15} />, run: () => void navigator.clipboard?.writeText('pip install cliq-lang').catch(() => {}), words: 'python install' },
      { label: 'Collapse the wavefunction', hint: 'Reversible, unlike the real one', icon: <Minimize2 size={15} />, run: () => setTimeout(collapseField, 150), words: 'measure particles easter' },
      calm
        ? { label: 'Resume motion', hint: 'Unleash the particles', icon: <Play size={15} />, run: () => setCalm(false), words: 'animation calm' }
        : { label: 'Pause motion', hint: 'The particles will wait', icon: <Pause size={15} />, run: () => setCalm(true), words: 'animation calm stop reduce' },
      ...([['GitHub', LINKS.repo], ['Releases', LINKS.releases], ['PyPI', LINKS.pypi], ['VS Code extension', LINKS.vscode], ['Changelog', LINKS.changelog]] as const)
        .map(([label, href]) => ({ label, hint: 'Opens in a new tab', icon: <ExternalLink size={15} />, run: out(href), words: 'link docs' })),
    ].filter((i) => !(systemReduced() && /motion|Collapse/.test(i.label)))
  }, [calm])

  const found = useMemo(() => {
    const parts = q.toLowerCase().split(/\s+/).filter(Boolean)
    return items.filter((i) => parts.every((p) => `${i.label} ${i.hint ?? ''} ${i.words ?? ''}`.toLowerCase().includes(p)))
  }, [q, items])

  useEffect(() => {
    const d = dialog.current!
    if (open && !d.open) {
      setQ(''); setAt(0)
      d.showModal()
      lockScroll(true)
    } else if (!open && d.open) d.close()
  }, [open])

  const closed = () => { lockScroll(false); onClose() }
  const choose = (i: Item | undefined) => {
    if (!i) return
    dialog.current?.close()
    lockScroll(false)
    requestAnimationFrame(i.run)
  }
  const move = (d: number) => {
    if (!found.length) return
    const next = (at + d + found.length) % found.length
    setAt(next)
    list.current?.children[next]?.scrollIntoView({ block: 'nearest' })
  }

  return (
    <dialog
      ref={dialog}
      onClose={closed}
      onClick={(e) => e.target === dialog.current && dialog.current.close()}
      aria-label="Command palette"
      data-lenis-prevent
      className="palette"
    >
      <div className="p-2">
        <label className="flex items-center gap-3 border-b border-hairline px-3 pb-2">
          <span className="font-mono text-sm text-cyan">cliq&gt;</span>
          <input
            autoFocus
            value={q}
            onChange={(e) => { setQ(e.target.value); setAt(0) }}
            onKeyDown={(e) => {
              if (e.key === 'ArrowDown') { e.preventDefault(); move(1) }
              if (e.key === 'ArrowUp') { e.preventDefault(); move(-1) }
              if (e.key === 'Enter') { e.preventDefault(); choose(found[at]) }
            }}
            role="combobox"
            aria-expanded="true"
            aria-controls="palette-list"
            aria-activedescendant={found[at] ? `palette-${at}` : undefined}
            aria-label="Search the site"
            placeholder="Where to? You may pick one basis state."
            className="h-11 w-full bg-transparent text-ink outline-none placeholder:text-ink-subtle"
          />
        </label>
        <ul ref={list} id="palette-list" role="listbox" aria-label="Results" className="max-h-[min(50vh,380px)] overflow-y-auto py-2">
          {found.map((i, n) => (
            <li
              key={i.label}
              id={`palette-${n}`}
              role="option"
              aria-selected={n === at}
              onPointerMove={() => setAt(n)}
              onClick={() => choose(i)}
              className={`flex cursor-pointer items-center gap-3 rounded-lg px-3 py-2.5 text-sm ${n === at ? 'bg-brand/20 text-ink' : 'text-ink-muted'}`}
            >
              <span aria-hidden className={n === at ? 'text-cyan' : 'text-ink-subtle'}>{i.icon}</span>
              <span className="flex-1">{i.label}</span>
              <span className="hidden text-xs text-ink-subtle sm:inline">{i.hint}</span>
              {n === at && <CornerDownLeft size={13} aria-hidden className="text-ink-subtle" />}
            </li>
          ))}
          {!found.length && <li className="px-3 py-8 text-center text-sm text-ink-subtle">Probability 0. Try another basis.</li>}
        </ul>
      </div>
    </dialog>
  )
}
