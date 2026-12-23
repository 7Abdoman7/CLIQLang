import { useCallback, useEffect, useLayoutEffect, useRef, useState } from 'react'
import { BookOpen, Command, Menu, Search, Star, X } from 'lucide-react'
import { gsap } from 'gsap'
import { ScrollTrigger } from 'gsap/ScrollTrigger'
import { PixelQ } from '@/components/Logo'
import { CommandPalette } from '@/components/CommandPalette'
import { LINKS } from '@/lib/links'
import { currentTab, keyOf, navItems, tabOfHash, type NavItem } from '@/lib/nav'
import { preload } from '@/lib/pages'
import { lockScroll, scrollTarget, scrollToId } from '@/lib/smoothScroll'

gsap.registerPlugin(ScrollTrigger)

const isMac = /Mac|iPhone|iPad/.test(navigator.userAgent)

export function Nav() {
  const [active, setActive] = useState('')
  const [hover, setHover] = useState<string | null>(null)
  const [scrolled, setScrolled] = useState(false)
  const [menu, setMenu] = useState(false)
  const [palette, setPalette] = useState(false)
  const bar = useRef<HTMLDivElement>(null)
  const list = useRef<HTMLUListElement>(null)
  const pill = useRef<HTMLSpanElement>(null)
  const burger = useRef<HTMLButtonElement>(null)

  // which section is under the bar, and how far down the page we are
  useEffect(() => {
    let frame = 0
    const read = () => {
      frame = 0
      setScrolled(window.scrollY > 24)
      const page = document.documentElement.scrollHeight - window.innerHeight
      if (bar.current) bar.current.style.transform = `scaleX(${page > 0 ? Math.min(1, window.scrollY / page) : 0})`
      if (location.hash.startsWith('#/')) { setActive(tabOfHash(location.hash)?.href ?? ''); return }
      const going = scrollTarget()
      if (going) { setActive(navItems.some((i) => i.id === going) ? going : ''); return }
      const line = window.innerHeight * 0.4
      let now = ''
      for (const item of navItems) {
        const id = item.id ?? item.section
        const r = id && document.getElementById(id)?.getBoundingClientRect()
        if (r && r.top <= line && r.bottom > line) now = keyOf(item)
      }
      setActive(now)
    }
    const queue = () => { frame ||= requestAnimationFrame(read) }
    read()
    window.addEventListener('scroll', queue, { passive: true })
    window.addEventListener('resize', queue)
    window.addEventListener('hashchange', queue)
    window.addEventListener('cliq:going', queue)
    return () => {
      cancelAnimationFrame(frame)
      window.removeEventListener('scroll', queue)
      window.removeEventListener('resize', queue)
      window.removeEventListener('hashchange', queue)
      window.removeEventListener('cliq:going', queue)
    }
  }, [])

  useEffect(() => { currentTab.key = active }, [active])

  // the highlight slides to the link under the pointer, else to the current section
  const place = useCallback(() => {
    const p = pill.current
    const target = hover ?? active
    const el = target ? list.current?.querySelector<HTMLElement>(`[data-key="${CSS.escape(target)}"]`) : null
    if (!p) return
    if (!el) { p.style.opacity = '0'; return }
    const first = p.style.opacity !== '1'
    if (first) p.style.transition = 'opacity .2s'
    p.style.width = `${el.offsetWidth}px`
    p.style.transform = `translateX(${el.offsetLeft}px)`
    p.style.opacity = '1'
    if (first) { void p.offsetWidth; p.style.transition = '' }
  }, [hover, active])
  useLayoutEffect(place, [place])
  useEffect(() => {
    document.fonts?.ready.then(place)
    window.addEventListener('resize', place)
    return () => window.removeEventListener('resize', place)
  }, [place])

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') { e.preventDefault(); setMenu(false); setPalette((v) => !v) }
      if (e.key === 'Escape') setMenu((v) => { if (v) burger.current?.focus(); return false })
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [])
  useEffect(() => {
    if (!menu) return
    lockScroll(true)
    const wide = window.matchMedia('(min-width: 1024px)')
    const close = () => wide.matches && setMenu(false)
    wide.addEventListener('change', close)
    return () => { lockScroll(false); wide.removeEventListener('change', close) }
  }, [menu])

  const go = (item: NavItem) => (e: React.MouseEvent) => {
    setMenu(false)
    if (!item.id) return
    e.preventDefault()
    const id = item.id
    requestAnimationFrame(() => scrollToId(id)) // after the menu has released the page
  }

  return (
    <>
      <header className={`fixed inset-x-0 top-0 z-50 px-3 transition-[padding] duration-500 ${scrolled ? 'pt-2.5' : 'pt-4 sm:pt-5'}`}>
        <nav aria-label="Main" data-scrolled={scrolled} className="nav-shell mx-auto flex h-14 items-center justify-between gap-2 rounded-2xl pl-4 pr-2">
          <a href="#top" onClick={go({ id: 'top', label: 'CLIQ' })} className="group flex items-center gap-2.5 rounded-lg font-semibold tracking-tight">
            <PixelQ className="size-6 transition-transform duration-500 group-hover:rotate-[360deg]" title="CLIQ" />
            <span>CLIQ</span>
          </a>
          {/* phones: where you are, in the space the tabs have on a larger screen */}
          <p aria-hidden className="min-w-0 flex-1 overflow-hidden text-center font-mono text-xs text-cyan max-[359px]:hidden lg:hidden">
            <span key={active} className="block truncate animate-in fade-in slide-in-from-bottom-3 duration-300">{navItems.find((i) => keyOf(i) === active)?.label}</span>
          </p>
          <ul ref={list} onPointerLeave={() => setHover(null)} className="relative hidden items-center lg:flex">
            <span ref={pill} aria-hidden className="nav-pill" />
            {navItems.map((item) => (
              <li key={keyOf(item)}>
                <a
                  data-key={keyOf(item)}
                  href={item.href ?? `#${item.id}`}
                  onClick={go(item)}
                  onPointerEnter={() => { setHover(keyOf(item)); preload(item.href) }}
                  onFocus={() => preload(item.href)}
                  aria-current={active === keyOf(item) ? 'true' : undefined}
                  className={`relative flex items-center gap-1.5 whitespace-nowrap rounded-lg px-2.5 py-2 text-sm transition-colors duration-300 xl:px-3 ${active === keyOf(item) || item.star ? 'text-ink' : 'text-ink-muted hover:text-ink'}`}
                >
                  {item.star && <BookOpen size={14} aria-hidden className="text-cyan" />}
                  {item.label}
                </a>
              </li>
            ))}
          </ul>
          <div className="flex items-center gap-1.5">
            <button type="button" onClick={() => setPalette(true)} aria-label="Open the command palette" className="hidden h-9 items-center gap-1.5 rounded-lg border border-hairline-strong bg-white/[0.03] px-2.5 font-mono text-xs text-ink-subtle transition-colors hover:border-ink-subtle hover:text-ink sm:inline-flex">
              {isMac ? <Command size={13} aria-hidden /> : <span>Ctrl</span>}K
            </button>
            <a href={LINKS.repo} className="hidden h-9 items-center gap-1.5 rounded-lg px-3 text-sm text-ink-muted transition-colors hover:text-ink md:inline-flex lg:hidden xl:inline-flex">
              <Star size={14} aria-hidden /> GitHub
            </a>
            <a href="#install" data-magnetic onClick={go({ id: 'install', label: 'Install' })} className="btn-shine inline-flex h-9 items-center rounded-lg bg-brand px-4 text-sm font-medium text-white transition-colors hover:bg-brand-hi">Install</a>
            <button ref={burger} type="button" onClick={() => setMenu((v) => !v)} aria-expanded={menu} aria-controls="phone-menu" aria-label={menu ? 'Close the menu' : 'Open the menu'} className="inline-flex size-10 items-center justify-center rounded-lg text-ink-muted hover:text-ink lg:hidden">
              {menu ? <X size={20} aria-hidden /> : <Menu size={20} aria-hidden />}
            </button>
          </div>
          <div aria-hidden className="absolute inset-x-5 bottom-0 h-px overflow-hidden">
            <div ref={bar} className="h-full origin-left bg-gradient-to-r from-brand via-brand-hi to-cyan" style={{ transform: 'scaleX(0)' }} />
          </div>
        </nav>
      </header>

      <div id="phone-menu" inert={!menu} data-open={menu} className="phone-menu fixed inset-0 z-40 flex flex-col justify-between overflow-y-auto px-6 pb-8 pt-24 lg:hidden">
        <ul className="space-y-1">
          {navItems.map((item, i) => (
            <li key={keyOf(item)} style={{ transitionDelay: menu ? `${80 + i * 45}ms` : '0ms' }}>
              <a href={item.href ?? `#${item.id}`} onClick={go(item)} onTouchStart={() => void preload(item.href)} aria-current={active === keyOf(item) ? 'true' : undefined} className="flex items-baseline justify-between gap-4 border-b border-hairline py-2.5 aria-[current]:border-brand-hi">
                <span className="flex items-center gap-2.5 whitespace-nowrap text-2xl font-semibold tracking-tight"><span aria-hidden className={`tnum w-6 font-mono text-xs font-normal ${active === keyOf(item) ? 'text-cyan' : 'text-ink-subtle'}`}>{i.toString(2).padStart(3, '0')}</span>{item.label}{item.star && <BookOpen size={18} aria-hidden className="text-cyan" />}</span>
                <span className="whitespace-nowrap text-right font-mono text-[11px] tracking-tighter text-ink-subtle max-[379px]:hidden">{item.hint}</span>
              </a>
            </li>
          ))}
        </ul>
        <div className="mt-6 grid grid-cols-2 gap-3">
          <button type="button" onClick={() => { setMenu(false); setPalette(true) }} className="inline-flex h-12 items-center justify-center gap-2 rounded-xl border border-hairline-strong bg-surface-2 text-sm font-medium"><Search size={16} aria-hidden /> Search</button>
          <a href={LINKS.repo} className="inline-flex h-12 items-center justify-center gap-2 rounded-xl border border-hairline-strong bg-surface-2 text-sm font-medium"><Star size={16} aria-hidden /> GitHub</a>
        </div>
        <p className="mt-5 font-mono text-xs text-ink-subtle">You opened a menu. It could have stayed closed. Now we know.</p>
      </div>

      <CommandPalette open={palette} onClose={() => setPalette(false)} />
    </>
  )
}
