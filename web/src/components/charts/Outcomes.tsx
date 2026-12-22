import { useState } from 'react'

const notes = [
  'Both qubits read 0.',
  'Qubit 0 says 0, qubit 1 says 1. Once they are entangled, this never happens.',
  'Qubit 0 says 1, qubit 1 says 0.',
  'Both qubits read 1.',
]

/** The live probability bars under the circuit. Point at one to hear about it. */
export function Probabilities({ labels, probs }: { labels: string[]; probs: number[] }) {
  const [on, setOn] = useState<number | null>(null)
  return (
    <div className="mt-2">
      <ul aria-label="Probability of each outcome">
        {labels.map((l, i) => (
          <li key={l}>
            <button type="button" onPointerEnter={() => setOn(i)} onPointerLeave={() => setOn(null)} onFocus={() => setOn(i)} onBlur={() => setOn(null)}
              className="flex w-full items-center gap-3 rounded-md py-0.5 text-left font-mono text-sm transition-colors hover:bg-surface-2">
              <span className={`w-12 ${on === i ? 'text-cyan' : 'text-ink-muted'}`}>{l}</span>
              <span className="h-3 flex-1 overflow-hidden rounded-full bg-surface-3" aria-hidden>
                <span className={`block h-full origin-left rounded-full bg-cyan ${on === i ? 'brightness-125' : ''}`} style={{ transform: `scaleX(${probs[i]})` }} />
              </span>
              <span className="tnum w-14 text-right text-ink">{(probs[i] * 100).toFixed(1)}%</span>
            </button>
          </li>
        ))}
      </ul>
      <p className="mt-1 min-h-4 font-mono text-xs text-ink-subtle" aria-live="polite">
        {on === null ? "First digit is qubit 0, as in CLIQ's own output." : `Amplitude ${Math.sqrt(probs[on]).toFixed(4)}. ${notes[on]}`}
      </p>
    </div>
  )
}

/** Measured results against the 50% the maths promises (the white line). Small: the pinned demo has one screen. */
export function Tally({ tally, onReset }: { tally: [number, number]; onReset: () => void }) {
  const total = tally[0] + tally[1]
  return (
    <div className="min-w-56 flex-1" role="group" aria-label={`${total} shots measured`}>
      {(['00', '11'] as const).map((l, i) => {
        const share = total ? tally[i] / total : 0
        return (
          <div key={l} className="flex items-center gap-2 font-mono text-xs leading-5" title={`${l}: ${tally[i]} of ${total} shots. The line marks 50%.`}>
            <span className="text-ink-muted">{l}</span>
            <div className="relative h-2 flex-1 rounded-full bg-surface-3" aria-hidden>
              <div className="h-full rounded-full bg-brand-hi transition-[width] duration-300" style={{ width: `${share * 100}%` }} />
              <span className="absolute -inset-y-0.5 left-1/2 w-px bg-ink" />
            </div>
            <span className="tnum w-24 text-right text-ink">{tally[i]} · {(share * 100).toFixed(1)}%</span>
          </div>
        )
      })}
      <button type="button" onClick={onReset} disabled={!total} className="block w-full text-right font-mono text-[11px] leading-4 text-ink-subtle enabled:hover:text-ink disabled:invisible">Reset {total} {total === 1 ? 'shot' : 'shots'}</button>
    </div>
  )
}
