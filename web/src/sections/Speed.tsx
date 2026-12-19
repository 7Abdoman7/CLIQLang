import { useRef, useState } from 'react'
import { gsap } from 'gsap'
import { ScrollTrigger } from 'gsap/ScrollTrigger'
import { useGSAP } from '@gsap/react'
import { Chip, Section } from '@/components/Section'
import facts from '@/data/facts.json'
import { LINKS } from '@/lib/links'

gsap.registerPlugin(ScrollTrigger, useGSAP)

type Row = { tool: string; name: string; process: number; sim: number; rss: number }
const b = facts.benchmark
const workloads = ['ghz', 'qft', 'random', 'vqe'] as const
const fmt = (s: number) => (s >= 10 ? s.toFixed(1) : s >= 1 ? s.toFixed(2) : s.toFixed(2)) + ' s'

export function Speed() {
  const root = useRef<HTMLDivElement>(null)
  const [w, setW] = useState<(typeof workloads)[number]>('random')
  const [cores, setCores] = useState(false)
  const rows: Row[] = ((cores ? b.allCores : b.oneThread) as Record<string, Row[]>)[w]
  const max = Math.max(...rows.map((r) => r.process))
  const loss = b.simLosses.find((l) => l.workload === w)

  useGSAP(() => {
    gsap.matchMedia().add('(prefers-reduced-motion: no-preference)', () => {
      gsap.fromTo('[data-bar]', { scaleX: 0 }, { scaleX: 1, duration: 1, ease: 'power3.out', stagger: 0.08, scrollTrigger: { trigger: root.current, start: 'top 70%' } })
    })
  }, { scope: root, dependencies: [w, cores], revertOnUpdate: true })

  return (
    <div ref={root}>
      <Section id="speed" eyebrow="Receipts" title="Fast. Embarrassingly fast. (Receipts below.)"
        sub={`${b.qubits} qubits, one thread, one pinned CPU, median of ${b.repeats}, against Qiskit Aer, Cirq, qsim and Qulacs. Every CLIQ result agrees with Aer. Yes, we checked.`}>
        <div className="panel p-5 sm:p-8">
          <div className="mb-6 flex flex-wrap items-center gap-3">
            <div role="tablist" aria-label="Workload" className="flex gap-1 rounded-lg bg-surface-2 p-1">
              {workloads.map((x) => (
                <button key={x} role="tab" aria-selected={w === x} onClick={() => setW(x)} className={`rounded-md px-3 py-1.5 font-mono text-sm transition-colors ${w === x ? 'bg-brand text-white' : 'text-ink-muted hover:text-ink'}`}>{x}</button>
              ))}
            </div>
            <label className="ml-auto flex items-center gap-2 text-sm text-ink-muted">
              <input type="checkbox" checked={cores} onChange={(e) => setCores(e.target.checked)} className="size-4 accent-[#2563eb]" />
              All {b.logicalCpus} cores (CLIQ and Aer only)
            </label>
          </div>
          <ul className="space-y-3" aria-label={`Whole-process time for ${w}, ${b.qubits} qubits`}>
            {rows.map((r) => {
              const us = r.tool === 'cliq'
              return (
                <li key={r.tool} className="grid grid-cols-[6.5rem_1fr_5rem] items-center gap-3 text-sm sm:grid-cols-[8rem_1fr_6rem]">
                  <span className={us ? 'font-semibold text-ink' : 'text-ink-muted'}>{r.name}</span>
                  <div className="h-4 overflow-hidden rounded-full bg-surface-3" aria-hidden>
                    <div data-bar className={`h-full origin-left rounded-full ${us ? 'bg-brand-hi' : 'bg-ink-subtle/60'}`} style={{ width: `${(r.process / max) * 100}%` }} />
                  </div>
                  <span className="tnum text-right font-mono text-ink">{fmt(r.process)}</span>
                </li>
              )
            })}
          </ul>
          <p className="mt-5 text-xs text-ink-subtle">Whole process, from launch to answer. Benchmarks run on a pinned CPU, so no cores were stressed in the making of this chart. Several were, but they signed waivers.</p>
        </div>

        {!cores && loss && (
          <div className="mt-4 rounded-xl border border-warn/40 bg-warn/5 p-5 text-sm text-ink-muted">
            <Chip>Where we lose</Chip>
            <p className="mt-3"><strong className="text-ink">{loss.winner}</strong> is faster at pure simulation on <code className="font-mono">{w}</code> ({fmt(loss.winnerSim)} against {fmt(loss.cliqSim)} for CLIQ). We count the whole process, so CLIQ is ahead on every row shown, and we will not pretend otherwise.</p>
          </div>
        )}

        <div className="mt-8 overflow-x-auto">
          <table className="w-full min-w-[520px] text-left text-sm">
            <caption className="sr-only">Process and simulation-only seconds for {w}, {b.qubits} qubits</caption>
            <thead className="text-ink-subtle"><tr><th className="py-2 font-normal">Tool</th><th className="font-normal">Process</th><th className="font-normal">Sim only</th><th className="font-normal">Peak memory</th></tr></thead>
            <tbody className="tnum font-mono">
              {rows.map((r) => (
                <tr key={r.tool} className="border-t border-hairline"><td className="py-2 font-sans">{r.name}</td><td>{fmt(r.process)}</td><td>{fmt(r.sim)}</td><td>{Math.round(r.rss)} MB</td></tr>
              ))}
            </tbody>
          </table>
        </div>
        <p className="mt-4 text-sm text-ink-subtle">{b.cpu}. Methodology and raw data: <a className="text-ink underline underline-offset-4" href={LINKS.benchmarks}>benchmarks/RESULTS.md</a>.</p>
      </Section>
    </div>
  )
}
