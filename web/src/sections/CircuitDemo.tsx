import { useRef, useState } from 'react'
import { ChevronLeft, ChevronRight } from 'lucide-react'
import { gsap } from 'gsap'
import { ScrollTrigger } from 'gsap/ScrollTrigger'
import { useGSAP } from '@gsap/react'
import { Chip } from '@/components/Section'
import { Terminal, P, C, Q } from '@/components/Terminal'
import { bell, h0, initial, labels, probs, type Amp } from '@/lib/quantum'

gsap.registerPlugin(ScrollTrigger, useGSAP)

const clamp = (x: number) => Math.min(1, Math.max(0, x))
const lerpN = (a: Amp, b: Amp, t: number): Amp => {
  const m = a.map((v, i) => v + (b[i] - v) * t)
  const n = Math.hypot(...m) || 1
  return m.map((v) => v / n) as Amp
}
// beat boundaries (fraction of the pinned scroll)
const BEATS = [0, 0.15, 0.4, 0.65, 0.85]
const beatOf = (p: number) => BEATS.filter((b) => p >= b).length - 1
const captions = [
  'Two qubits. They start boring. Like all of us before coffee.',
  'Superposition. It is both. Do not ask it to pick. Yet.',
  'Entanglement. Two qubits, one opinion.',
  'Results may vary. Statistically they will not.',
  'That is the real thing: the same two lines, run by CLIQ.',
]

export function CircuitDemo() {
  const root = useRef<HTMLElement>(null)
  const [p, setP] = useState(0)
  const [tally, setTally] = useState<[number, number]>([0, 0])
  const [pinned, setPinned] = useState(false)

  useGSAP(() => {
    const mm = gsap.matchMedia()
    mm.add('(min-width: 768px) and (prefers-reduced-motion: no-preference)', () => {
      setPinned(true)
      const st = ScrollTrigger.create({
        trigger: root.current, start: 'top top', end: '+=260%', pin: true, scrub: 0.6, anticipatePin: 1,
        onUpdate: (s) => setP(s.progress),
      })
      return () => { st.kill(); setPinned(false) }
    })
  }, { scope: root })

  const t1 = clamp((p - 0.15) / 0.25)
  const t2 = clamp((p - 0.4) / 0.25)
  const afterH = lerpN(initial, h0(initial), t1)
  const state = lerpN(afterH, bell, t2 * (t1 >= 1 ? 1 : 0))
  const pr = probs(t2 > 0 ? state : afterH)
  const beat = beatOf(p)
  const measured = p >= 0.65
  const total = tally[0] + tally[1]
  const caption = total >= 100 ? 'You have rediscovered the law of large numbers.' : total >= 20 ? 'Statistics is fun. Please stop. You have enough data.' : captions[beat]
  const bp = probs(bell)

  const measure = () => {
    const r = Math.random() < bp[0] ? 0 : 1
    setTally((t) => (r ? [t[0], t[1] + 1] : [t[0] + 1, t[1]]))
  }
  const step = (d: number) => setP(BEATS[Math.min(BEATS.length - 1, Math.max(0, beat + d))] + 0.001)

  return (
    <section ref={root} id="demo" aria-labelledby="demo-h" className="relative">
      <div className={`mx-auto flex w-full max-w-[1200px] flex-col justify-center px-4 py-16 sm:px-6 ${pinned ? 'h-screen py-20' : 'md:py-24'}`}>
        <header className="mb-8 max-w-3xl">
          <p className="eyebrow mb-3">Live demo</p>
          <h2 id="demo-h" className="display-lg">Watch me build a quantum computer.</h2>
          <p className="mt-3 text-ink-muted">{pinned ? 'Keep scrolling. The circuit builds itself.' : 'Step through it with the buttons.'}</p>
        </header>

        <div className="grid gap-5 lg:grid-cols-[1.25fr_1fr]">
          <div className="panel p-4 sm:p-6">
            <svg viewBox="0 0 520 170" className="w-full" role="img" aria-label="Circuit: a Hadamard gate on qubit 0, then a controlled-X from qubit 0 to qubit 1, then measurement">
              {[40, 120].map((y, i) => (
                <g key={y}>
                  <text x="0" y={y + 5} fill="#8a8f98" fontSize="13" fontFamily="var(--font-mono)">q{i}</text>
                  <line x1="34" x2="510" y1={y} y2={y} stroke="#34343a" strokeWidth="2" />
                  <line x1="34" x2={34 + 476 * clamp(p / 0.15)} y1={y} y2={y} stroke="#7dd3fc" strokeWidth="2" opacity="0.7" />
                </g>
              ))}
              <g opacity={t1} transform={`translate(${(1 - t1) * -30},0)`}>
                <rect x="100" y="20" width="40" height="40" rx="6" fill="#2563eb" />
                <text x="120" y="46" textAnchor="middle" fill="#fff" fontSize="18" fontWeight="600" fontFamily="var(--font-mono)">H</text>
              </g>
              <g opacity={t2}>
                <line x1="250" x2="250" y1="40" y2={40 + 80 * t2} stroke="#7dd3fc" strokeWidth="2" />
                <circle cx="250" cy="40" r="6" fill="#7dd3fc" />
                <g opacity={t2 > 0.9 ? 1 : 0}>
                  <circle cx="250" cy="120" r="14" fill="#010102" stroke="#7dd3fc" strokeWidth="2" />
                  <path d="M250 106v28M236 120h28" stroke="#7dd3fc" strokeWidth="2" />
                </g>
              </g>
              <g opacity={measured ? 1 : 0}>
                {[40, 120].map((y) => (
                  <g key={y}>
                    <rect x="370" y={y - 20} width="40" height="40" rx="6" fill="#18191a" stroke="#34343a" />
                    <path d={`M378 ${y + 8}a12 12 0 0 1 24 0M390 ${y + 8}l7-12`} stroke="#d0d6e0" strokeWidth="2" fill="none" />
                  </g>
                ))}
              </g>
            </svg>

            <div className="mt-2 space-y-2.5" aria-hidden>
              {labels.map((l, i) => (
                <div key={l} className="flex items-center gap-3 font-mono text-sm">
                  <span className="w-12 text-ink-muted">{l}</span>
                  <div className="h-3 flex-1 overflow-hidden rounded-full bg-surface-3">
                    <div className="h-full origin-left rounded-full bg-cyan" style={{ transform: `scaleX(${pr[i]})` }} />
                  </div>
                  <span className="tnum w-14 text-right text-ink">{(pr[i] * 100).toFixed(1)}%</span>
                </div>
              ))}
            </div>
            <p className="mt-2 font-mono text-xs text-ink-subtle">First digit is qubit 0, as in CLIQ's own output.</p>

            <div className="mt-5 flex flex-wrap items-center gap-3">
              <button type="button" onClick={measure} disabled={!measured} className="rounded-lg bg-brand px-4 py-2 text-sm font-medium text-white transition-colors enabled:hover:bg-brand-hi disabled:cursor-not-allowed disabled:opacity-40">
                Measure!
              </button>
              <span className="tnum font-mono text-sm text-ink-muted">00: {tally[0]} · 11: {tally[1]}</span>
              {!pinned && (
                <span className="ml-auto flex gap-2">
                  <button type="button" aria-label="Previous step" onClick={() => step(-1)} className="rounded-md border border-hairline-strong p-2 hover:border-ink-subtle"><ChevronLeft size={16} /></button>
                  <button type="button" aria-label="Next step" onClick={() => step(1)} className="rounded-md border border-hairline-strong p-2 hover:border-ink-subtle"><ChevronRight size={16} /></button>
                </span>
              )}
            </div>
          </div>

          <div className="flex flex-col gap-4">
            <p className="min-h-[3.5rem] text-xl font-medium tracking-tight text-ink" aria-live="polite">{caption}</p>
            <div className={`transition-opacity duration-500 ${beat >= 4 || !pinned ? 'opacity-100' : 'opacity-25'}`}>
              <Terminal title="bell.cliq">
{`# two qubits that always agree
H [0]
X [0] [1]

`}<P>cliq bell.cliq</P>{`
cliq> run
Final State Vector:
`}<Q>{`  |00⟩ : ${Math.sqrt(bp[0]).toFixed(4)} (P = ${bp[0].toFixed(6)})
  |11⟩ : ${Math.sqrt(bp[3]).toFixed(4)} (P = ${bp[3].toFixed(6)})`}</Q>{`
`}<C># the bars above run the same two gates</C>
              </Terminal>
            </div>
            <div><Chip>Simulated on your CPU. Real quantum hardware has opinions of its own.</Chip></div>
          </div>
        </div>
      </div>
    </section>
  )
}
