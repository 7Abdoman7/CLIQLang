import { useState } from 'react'
import { Chip, Section } from '@/components/Section'
import { CompareBars, type Row } from '@/components/charts/CompareBars'
import { ScalingChart, type Series } from '@/components/charts/ScalingChart'
import { Segmented } from '@/components/charts/Segmented'
import { fmtTime, fmtValue, METRICS, type Metric } from '@/components/charts/metrics'
import facts from '@/data/facts.json'
import { LINKS } from '@/lib/links'

const b = facts.benchmark
const workloads = ['ghz', 'qft', 'random', 'vqe'] as const

export function Speed() {
  const [w, setW] = useState<(typeof workloads)[number]>('random')
  const [cores, setCores] = useState(false)
  const [metric, setMetric] = useState<Metric>('process')
  const rows: Row[] = ((cores ? b.allCores : b.oneThread) as Record<string, Row[]>)[w]
  const series = ((cores ? b.scaling.allCores : b.scaling.oneThread) as Record<string, Series[]>)[w]
  // "where we lose" is computed for whatever is on screen, never assumed
  const us = rows.find((r) => r.tool === 'cliq')!
  const best = rows.reduce((a, r) => (r[metric] < a[metric] ? r : a))
  const lost = best.tool !== 'cliq'
  const simBest = rows.reduce((a, r) => (r.sim < a.sim ? r : a))
  const hiddenLoss = metric === 'process' && !lost && simBest.tool !== 'cliq'
  const metricName = METRICS.find((m) => m.id === metric)!.label.toLowerCase()

  return (
    <div>
      <Section id="speed" eyebrow="Receipts" title="Fast. Embarrassingly fast. (Receipts below.)"
        sub={`${b.qubits} qubits, one thread, one pinned CPU, median of ${b.repeats}, against Qiskit Aer, Cirq, qsim and Qulacs. Every CLIQ result agrees with Aer. Yes, we checked.`}>
        <div className="panel p-5 sm:p-8">
          <div className="mb-6 flex flex-wrap items-center gap-3">
            <Segmented label="Workload" mono options={workloads.map((x) => ({ id: x, label: x }))} value={w} onChange={setW} />
            <Segmented label="Measure" options={METRICS} value={metric} onChange={setMetric} />
            <label className="flex items-center gap-2 py-1 sm:ml-auto text-sm text-ink-muted">
              <input type="checkbox" checked={cores} onChange={(e) => setCores(e.target.checked)} className="size-4 accent-[#2563eb]" />
              All {b.logicalCpus} cores (CLIQ and Aer only)
            </label>
          </div>
          <CompareBars rows={rows} metric={metric} label={`${metricName} for ${w}, ${b.qubits} qubits`} />
          <p className="mt-5 text-xs text-ink-subtle">{metric === 'process' ? 'Whole process, from launch to answer.' : metric === 'sim' ? 'Simulation only, the launch not counted.' : 'Peak memory of the whole process.'} Benchmarks run on a pinned CPU, so no cores were stressed in the making of this chart. Several were, but they signed waivers.</p>
        </div>

        {(lost || hiddenLoss) && (
          <div className="mt-4 rounded-xl border border-warn/40 bg-warn/5 p-5 text-sm text-ink-muted">
            <Chip>Where we lose</Chip>
            {lost ? (
              <p className="mt-3"><strong className="text-ink">{best.name}</strong> beats CLIQ on {metricName} for <code className="font-mono">{w}</code> ({fmtValue(metric, best[metric])} against {fmtValue(metric, us[metric])}). It is right there in the bars above, and we will not pretend otherwise.</p>
            ) : (
              <p className="mt-3"><strong className="text-ink">{simBest.name}</strong> is faster at pure simulation on <code className="font-mono">{w}</code> ({fmtTime(simBest.sim)} against {fmtTime(us.sim)} for CLIQ). These bars count the whole process, where CLIQ is ahead, and we will not pretend that is the same thing.</p>
            )}
          </div>
        )}

        <div className="panel mt-4 p-5 sm:p-8">
          <h3 className="text-lg font-semibold tracking-tight text-ink">Now add qubits</h3>
          <p className="mb-5 mt-1 text-sm text-ink-muted">Same filters as above. Hover, tap or use the arrow keys. {metric === 'rss' ? 'Memory starts at zero.' : 'Time is on a log scale: each line up is ten times slower, which is how exponentials like to be drawn.'}</p>
          <ScalingChart series={series} metric={metric} label={`${metricName} against qubit count for ${w}`} />
        </div>

        <div className="mt-8 overflow-x-auto">
          <table className="w-full text-left text-xs sm:min-w-[520px] sm:text-sm">
            <caption className="sr-only">Process and simulation-only seconds for {w}, {b.qubits} qubits</caption>
            <thead className="text-ink-subtle"><tr><th className="py-2 font-normal">Tool</th><th className="font-normal">Process</th><th className="font-normal">Sim only</th><th className="font-normal">Peak memory</th></tr></thead>
            <tbody className="tnum font-mono">
              {rows.map((r) => (
                <tr key={r.tool} className="border-t border-hairline"><td className="py-2 font-sans">{r.name}</td><td>{fmtTime(r.process)}</td><td>{fmtTime(r.sim)}</td><td>{Math.round(r.rss)} MB</td></tr>
              ))}
            </tbody>
          </table>
        </div>
        <p className="mt-4 text-sm text-ink-subtle">{b.cpu}. Methodology and raw data: <a className="text-ink underline underline-offset-4" href={LINKS.benchmarks}>benchmarks/RESULTS.md</a>.</p>
      </Section>
    </div>
  )
}
