import { useEffect, useRef, useState } from 'react'
import { Star } from 'lucide-react'
import { gsap } from 'gsap'
import { ScrollTrigger } from 'gsap/ScrollTrigger'
import { PixelQ } from '@/components/Logo'
import { LINKS } from '@/lib/links'
import { scrollToId } from '@/lib/smoothScroll'

gsap.registerPlugin(ScrollTrigger)

const items = [
  ['demo', 'Demo'],
  ['why', 'Why CLIQ'],
  ['speed', 'Speed'],
  ['playground', 'Playground'],
  ['install', 'Install'],
] as const

export function Nav() {
  const [hidden, setHidden] = useState(false)
  const bar = useRef<HTMLDivElement>(null)

  useEffect(() => {
    let last = window.scrollY
    const onScroll = () => {
      const y = window.scrollY
      setHidden(y > last && y > 160)
      last = y
    }
    window.addEventListener('scroll', onScroll, { passive: true })
    const tween = gsap.fromTo(bar.current, { scaleX: 0 }, {
      scaleX: 1, ease: 'none',
      scrollTrigger: { trigger: document.documentElement, start: 'top top', end: 'bottom bottom', scrub: 0.3 },
    })
    return () => {
      window.removeEventListener('scroll', onScroll)
      tween.scrollTrigger?.kill()
      tween.kill()
    }
  }, [])

  const go = (id: string) => (e: React.MouseEvent) => { e.preventDefault(); scrollToId(id) }

  return (
    <header className={`fixed inset-x-0 top-0 z-50 transition-transform duration-300 ${hidden ? '-translate-y-full' : ''}`}>
      <nav aria-label="Main" className="border-b border-hairline bg-canvas/70 backdrop-blur-xl">
        <div className="mx-auto flex h-14 max-w-[1200px] items-center justify-between px-4 sm:px-6">
          <a href="#top" onClick={go('top')} className="flex items-center gap-2.5 font-semibold tracking-tight">
            <PixelQ className="size-6" title="CLIQ" />
            <span>CLIQ</span>
          </a>
          <ul className="hidden items-center gap-1 md:flex">
            {items.map(([id, label]) => (
              <li key={id}>
                <a href={`#${id}`} onClick={go(id)} className="rounded-md px-3 py-2 text-sm text-ink-muted transition-colors hover:text-ink">{label}</a>
              </li>
            ))}
          </ul>
          <div className="flex items-center gap-2">
            <a href={LINKS.repo} className="hidden items-center gap-1.5 rounded-md border border-hairline-strong px-3 py-1.5 text-sm text-ink-muted transition-colors hover:text-ink sm:inline-flex">
              <Star size={14} aria-hidden /> GitHub
            </a>
            <a href="#install" onClick={go('install')} className="rounded-md bg-brand px-3.5 py-1.5 text-sm font-medium text-white transition-colors hover:bg-brand-hi">Install</a>
          </div>
        </div>
        <div ref={bar} className="absolute inset-x-0 bottom-0 h-px origin-left bg-cyan/70" aria-hidden />
      </nav>
    </header>
  )
}
