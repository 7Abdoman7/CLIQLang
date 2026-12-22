import { useEffect, useRef, useState, type KeyboardEvent, type PointerEvent } from 'react'
import { fmtValue, type Metric } from './metrics'

export type Series = { tool: string; name: string; points: { q: number; process: number; sim: number | null; rss: number }[] }

// one fixed colour per tool, checked for colour-blind separation on this surface
const COLOR: Record<string, string> = { cliq: '#3987e5', 'qiskit-aer': '#d95926', cirq: '#199e70', qsim: '#c98500', qulacs: '#d55181' }
const H = 320
const M = { top: 12, right: 84, bottom: 34, left: 56 }

export function ScalingChart({ series, metric, label }: { series: Series[]; metric: Metric; label: string }) {
  const box = useRef<HTMLDivElement>(null)
  const [width, setWidth] = useState(640)
  const [hidden, setHidden] = useState<string[]>([])
  const [at, setAt] = useState<number | null>(null)

  useEffect(() => {
    const ro = new ResizeObserver(([e]) => setWidth(Math.max(280, e.contentRect.width)))
    ro.observe(box.current!)
    return () => ro.disconnect()
  }, [])

  const narrow = width < 520
  const right = narrow ? 14 : M.right
  const qs = [...new Set(series.flatMap((s) => s.points.map((p) => p.q)))].sort((a, b) => a - b)
  const shown = series.filter((s) => !hidden.includes(s.tool))
  const values = shown.flatMap((s) => s.points.map((p) => p[metric])).filter((v): v is number => v !== null && v > 0)

  // time spans five orders of magnitude, so it gets a log scale; memory is drawn from zero
  const log = metric !== 'rss'
  const lo = log ? Math.floor(Math.log10(Math.min(...values, 1))) : 0
  const hi = log ? Math.ceil(Math.log10(Math.max(...values, 1))) : Math.ceil(Math.max(...values, 1) / 500) * 500
  const yTicks = log
    ? Array.from({ length: hi - lo + 1 }, (_, i) => 10 ** (lo + i))
    : Array.from({ length: 5 }, (_, i) => (hi / 4) * i)
  const x = (q: number) => M.left + ((q - qs[0]) / (qs[qs.length - 1] - qs[0])) * (width - M.left - right)
  const y = (v: number) => M.top + (1 - (log ? (Math.log10(v) - lo) / (hi - lo) : v / hi)) * (H - M.top - M.bottom)
  const tick = (v: number) => (metric === 'rss' ? `${v} MB` : v >= 1 ? `${v} s` : v >= 0.001 ? `${Math.round(v * 1000)} ms` : `${Math.round(v * 1e6)} µs`)

  const lines = shown.map((s) => {
    const pts = s.points.filter((p) => p[metric] !== null && (!log || p[metric]! > 0))
    return { ...s, pts, d: pts.map((p, i) => `${i ? 'L' : 'M'}${x(p.q).toFixed(1)} ${y(p[metric]!).toFixed(1)}`).join('') }
  })

  // end-of-line names, nudged apart so they never sit on top of each other
  const ends = lines.filter((l) => l.pts.length).map((l) => ({ tool: l.tool, name: l.name, y: y(l.pts[l.pts.length - 1][metric]!) })).sort((a, b) => a.y - b.y)
  ends.forEach((e, i) => { if (i) e.y = Math.max(e.y, ends[i - 1].y + 14) })

  const index = at === null ? null : Math.min(qs.length - 1, at)
  const q = index === null ? null : qs[index]
  const readout = q === null ? [] : shown
    .map((s) => ({ ...s, v: s.points.find((p) => p.q === q)?.[metric] ?? null }))
    .sort((a, b) => (a.v ?? Infinity) - (b.v ?? Infinity))

  const onPointer = (e: PointerEvent<SVGSVGElement>) => {
    const px = e.clientX - e.currentTarget.getBoundingClientRect().left
    setAt(qs.reduce((best, v, i) => (Math.abs(x(v) - px) < Math.abs(x(qs[best]) - px) ? i : best), 0))
  }
  const onKey = (e: KeyboardEvent) => {
    if (e.key === 'Escape') return setAt(null)
    const d = e.key === 'ArrowRight' ? 1 : e.key === 'ArrowLeft' ? -1 : 0
    if (!d) return
    e.preventDefault()
    setAt((i) => (i === null ? qs.length - 1 : Math.min(qs.length - 1, Math.max(0, i + d))))
  }

  return (
    <div>
      <div className="mb-3 flex flex-wrap gap-2" role="group" aria-label="Show or hide tools">
        {series.map((s) => {
          const on = !hidden.includes(s.tool)
          return (
            <button key={s.tool} type="button" aria-pressed={on}
              onClick={() => setHidden((h) => (on ? (shown.length > 1 ? [...h, s.tool] : h) : h.filter((t) => t !== s.tool)))}
              className={`flex items-center gap-2 rounded-full border px-3 py-1 text-xs transition-colors ${on ? 'border-hairline-strong text-ink' : 'border-hairline text-ink-subtle line-through'}`}>
              <span aria-hidden className="h-0.5 w-3 rounded-full" style={{ background: on ? COLOR[s.tool] : 'currentColor' }} />
              {s.name}
            </button>
          )
        })}
      </div>

      <div ref={box} className="relative">
        <svg width={width} height={H} className="block max-w-full touch-pan-y select-none" role="img" tabIndex={0}
          aria-label={`${label}. Use the left and right arrow keys to read the values.`}
          onPointerMove={onPointer} onPointerDown={onPointer} onPointerLeave={(e) => { if (e.pointerType === 'mouse') setAt(null) }}
          onKeyDown={onKey} onBlur={() => setAt(null)}>
          {yTicks.map((v) => (
            <g key={v}>
              <line x1={M.left} x2={width - right} y1={y(v)} y2={y(v)} stroke="#23252a" />
              <text x={M.left - 8} y={y(v) + 4} textAnchor="end" fontSize="11" fill="#8a8f98" className="tnum">{tick(v)}</text>
            </g>
          ))}
          {qs.filter((v) => !narrow || v !== 22).map((v) => (
            <text key={v} x={x(v)} y={H - 16} textAnchor="middle" fontSize="11" fill="#8a8f98">{v}</text>
          ))}
          <text x={(M.left + width - right) / 2} y={H - 1} textAnchor="middle" fontSize="11" fill="#8a8f98">qubits</text>
          {q !== null && <line x1={x(q)} x2={x(q)} y1={M.top} y2={H - M.bottom} stroke="#7dd3fc" strokeDasharray="3 3" />}
          {lines.map((l) => (
            <g key={l.tool}>
              <path d={l.d} fill="none" stroke={COLOR[l.tool]} strokeWidth={l.tool === 'cliq' ? 3 : 2} strokeLinejoin="round" strokeLinecap="round" />
              {l.pts.map((p) => (
                <circle key={p.q} cx={x(p.q)} cy={y(p[metric]!)} r={p.q === q ? 5 : 2.5} fill={COLOR[l.tool]} stroke="#0f1011" strokeWidth={p.q === q ? 2 : 0} />
              ))}
            </g>
          ))}
          {!narrow && ends.map((e) => (
            <text key={e.tool} x={width - right + 8} y={e.y + 4} fontSize="11" fill="#d0d6e0">{e.name}</text>
          ))}
        </svg>

        {q !== null && (
          <div role="status" className="pointer-events-none absolute top-2 z-10 min-w-44 rounded-lg border border-hairline-strong bg-surface-2/95 p-3 text-xs shadow-xl"
            style={x(q) > width / 2 ? { right: width - x(q) + 12 } : { left: x(q) + 12 }}>
            <p className="mb-1.5 font-mono text-ink-subtle">{q} qubits</p>
            {readout.map((r) => (
              <p key={r.tool} className="flex items-center gap-2 py-0.5 text-ink-muted">
                <span aria-hidden className="h-0.5 w-3 rounded-full" style={{ background: COLOR[r.tool] }} />
                {r.name}
                <span className="tnum ml-auto pl-3 font-mono text-ink">{fmtValue(metric, r.v)}</span>
              </p>
            ))}
          </div>
        )}
      </div>
    </div>
  )
}
