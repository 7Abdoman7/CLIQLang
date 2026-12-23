import { useRef, useState } from 'react'
import { gsap } from 'gsap'
import { ScrollTrigger } from 'gsap/ScrollTrigger'
import { useGSAP } from '@gsap/react'
import { fmtValue, type Metric } from './metrics'

gsap.registerPlugin(ScrollTrigger, useGSAP)

export type Row = { tool: string; name: string; process: number; sim: number; rss: number }

function verdict(row: Row, base: Row, metric: Metric) {
  if (row.tool === base.tool) return 'The yardstick.'
  const x = row[metric] / base[metric]
  const what = metric === 'rss' ? 'memory' : 'time'
  if (Math.abs(x - 1) < 0.05) return `A photo finish with ${base.name}.`
  if (x > 1) return `${x.toFixed(1)}× the ${what} of ${base.name}.`
  return `${x.toFixed(2)}× the ${what} of ${base.name}. Show-off.`
}

const touch = window.matchMedia('(hover: none)').matches

export function CompareBars({ rows, metric, label }: { rows: Row[]; metric: Metric; label: string }) {
  const root = useRef<HTMLDivElement>(null)
  const [baseTool, setBaseTool] = useState('cliq')
  const [hover, setHover] = useState<string | null>(null)
  const base = rows.find((r) => r.tool === baseTool) ?? rows[0]
  const max = Math.max(...rows.map((r) => r[metric]))
  const shown = rows.find((r) => r.tool === hover)

  // grow the bars once when first seen; later changes glide with a CSS transition
  useGSAP(() => {
    gsap.matchMedia().add('(prefers-reduced-motion: no-preference)', () => {
      gsap.from('[data-grow]', { scaleX: 0, duration: 1, ease: 'power3.out', stagger: 0.08, scrollTrigger: { trigger: root.current, start: 'top 80%', once: true } })
    })
  }, { scope: root })

  return (
    <div ref={root}>
      <ul className="space-y-1" aria-label={label}>
        {rows.map((r) => {
          const us = r.tool === 'cliq'
          const isBase = r.tool === base.tool
          return (
            <li key={r.tool}>
              <button type="button" aria-pressed={isBase} title={`Compare the others with ${r.name}`}
                onClick={() => setBaseTool(r.tool)}
                onPointerEnter={() => setHover(r.tool)} onPointerLeave={() => setHover(null)}
                onFocus={() => setHover(r.tool)} onBlur={() => setHover(null)}
                className={`grid w-full cursor-pointer grid-cols-[6.5rem_1fr_5rem] items-center gap-3 rounded-lg px-2 py-1.5 text-left text-sm transition-colors hover:bg-surface-2 sm:grid-cols-[8rem_1fr_6rem] ${isBase ? 'bg-surface-2' : ''} max-sm:grid-cols-[5rem_1fr_4rem] max-sm:py-2.5`}>
                <span className={us ? 'font-semibold text-ink' : 'text-ink-muted'}>{r.name}</span>
                <span className="block h-4 overflow-hidden rounded-full bg-surface-3" aria-hidden>
                  <span data-grow className="block h-full origin-left">
                    <span className={`block h-full rounded-full transition-[width,filter] duration-500 ${us ? 'bg-brand-hi' : 'bg-ink-subtle/60'} ${hover === r.tool ? 'brightness-125' : ''}`} style={{ width: `${(r[metric] / max) * 100}%` }} />
                  </span>
                </span>
                <span className="tnum text-right font-mono text-ink">{fmtValue(metric, r[metric])}</span>
              </button>
            </li>
          )
        })}
      </ul>
      <p className="mt-3 min-h-10 px-2 font-mono text-xs text-cyan" aria-live="polite">
        {shown ? `${shown.name}: ${verdict(shown, base, metric)}` : `Comparing with ${base.name}. ${touch ? 'Tap' : 'Point at a bar, or click'} one to make it the yardstick.`}
      </p>
    </div>
  )
}
