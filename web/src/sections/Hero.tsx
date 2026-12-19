import { useRef } from 'react'
import { ArrowRight } from 'lucide-react'
import { gsap } from 'gsap'
import { ScrollTrigger } from 'gsap/ScrollTrigger'
import { useGSAP } from '@gsap/react'
import SplitText from '@/components/SplitText'
import { PixelQ } from '@/components/Logo'
import { Terminal, P, C, Q } from '@/components/Terminal'
import facts from '@/data/facts.json'
import { LINKS } from '@/lib/links'
import { scrollToId } from '@/lib/smoothScroll'
import { bell, probs } from '@/lib/quantum'

gsap.registerPlugin(ScrollTrigger, useGSAP)

export function Hero() {
  const root = useRef<HTMLElement>(null)
  const q = useRef<SVGSVGElement>(null)
  const p = probs(bell)

  useGSAP(() => {
    const mm = gsap.matchMedia()
    mm.add('(prefers-reduced-motion: no-preference)', () => {
      const layers = gsap.utils.toArray<SVGGElement>('[data-layer]', q.current!)
      // the logo assembles from its squares, shadow layers first
      gsap.from(q.current!.querySelectorAll('rect'), {
        x: () => gsap.utils.random(-60, 60), y: () => gsap.utils.random(-60, 60), opacity: 0, scale: 0.4,
        transformOrigin: '50% 50%', duration: 1.1, ease: 'expo.out', stagger: { amount: 0.5, from: 'random' },
      })
      // and unstacks as you leave the hero
      layers.forEach((g, i) => {
        gsap.to(g, {
          x: i * 7, y: -i * 7, ease: 'none',
          scrollTrigger: { trigger: root.current, start: 'top top', end: 'bottom top', scrub: 0.6 },
        })
      })
      gsap.from('[data-hero-in]', { y: 24, opacity: 0, duration: 0.9, ease: 'power3.out', stagger: 0.12, delay: 0.5 })
      gsap.to('[data-hero-term]', {
        yPercent: -8, scale: 0.94, ease: 'power2.inOut',
        scrollTrigger: { trigger: root.current, start: 'top top', end: 'bottom top', scrub: 0.6 },
      })
    })
  }, { scope: root })

  return (
    <section ref={root} id="top" className="relative flex min-h-[100svh] flex-col items-center justify-center overflow-hidden px-4 pb-16 pt-28 text-center">
      <div aria-hidden className="pointer-events-none absolute left-1/2 top-[8%] -z-0 h-[560px] w-[900px] max-w-[140vw] -translate-x-1/2 rounded-full opacity-[0.14] blur-3xl" style={{ background: 'radial-gradient(closest-side, #2563eb, transparent)' }} />
      <PixelQ ref={q} className="pointer-events-none absolute left-1/2 top-24 -z-0 size-[min(60vw,420px)] -translate-x-1/2 opacity-[0.09]" />
      <div className="relative z-10 mx-auto max-w-4xl">
        <p data-hero-in className="eyebrow mb-5">v{facts.version} · MIT · one binary</p>
        <h1 className="display-xl">
          <SplitText text="Quantum circuits in your terminal." tag="span" splitType="words" effect="rise" trigger="load" delay={40} className="display-xl" textAlign="center" />
        </h1>
        <p data-hero-in className="mx-auto mt-5 max-w-xl font-mono text-sm text-ink-subtle">One binary. Zero runtimes. A suspicious amount of qubits.</p>
        <p data-hero-in className="mx-auto mt-6 max-w-2xl text-lg text-ink-muted">
          Write a circuit in plain text. Step through it gate by gate. Watch the state change. No Java. No runtime. No excuses.
        </p>
        <div data-hero-in className="mt-8 flex flex-wrap items-center justify-center gap-3">
          <a href="#install" onClick={(e) => { e.preventDefault(); scrollToId('install') }} className="inline-flex items-center gap-2 rounded-lg bg-brand px-5 py-3 font-medium text-white transition-colors hover:bg-brand-hi">
            Install in 10 seconds <ArrowRight size={16} aria-hidden />
          </a>
          <a href={LINKS.playground} className="inline-flex items-center rounded-lg border border-hairline-strong px-5 py-3 font-medium text-ink-muted transition-colors hover:border-ink-subtle hover:text-ink">
            Try it in your browser
          </a>
        </div>
        <p data-hero-in className="mt-4 text-sm text-ink-subtle">Free forever. Operators are standing by. They are also qubits, so they are in several states.</p>
      </div>
      <div data-hero-term className="relative z-10 mt-12 w-full max-w-xl text-left">
        <Terminal title="bell.cliq">
{`# two qubits that always agree
H [0]
X [0] [1]

`}<P>cliq bell.cliq</P>{`
cliq> run
Final State Vector:
`}<Q>{`  |00⟩ : ${Math.sqrt(p[0]).toFixed(4)} (P = ${p[0].toFixed(6)})
  |11⟩ : ${Math.sqrt(p[3]).toFixed(4)} (P = ${p[3].toFixed(6)})`}</Q>{`
`}<C># results may vary (they will not, we seeded it)</C>
        </Terminal>
      </div>
    </section>
  )
}
