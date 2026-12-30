import { lazy, Suspense, useEffect, useRef, useState } from 'react'
import { Check, Eye, EyeOff, MousePointerClick, Play, RotateCcw, Square } from 'lucide-react'
import { CopyButton } from '@/components/CopyButton'
import { simulate, type CheckResult, type RunResult } from './runner'
import { load, save } from './store'
import { Code } from './Code'
import type { BuilderHandle } from './Builder'

// the gates, their styles and their worker arrive only when someone asks to click
const Builder = lazy(() => import('./Builder'))
// the textarea's line height and top padding, for the mark on the selected gate's line
const LINE = 22.75, PAD = 16

const button = 'inline-flex min-h-8 items-center gap-1.5 rounded-md border border-hairline-strong px-3 py-1.5 text-sm text-ink-muted transition-colors hover:border-brand-hi hover:text-ink disabled:opacity-40'
const primary = 'inline-flex min-h-8 items-center gap-1.5 rounded-md bg-brand px-3.5 py-1.5 text-sm font-medium text-white transition-colors hover:bg-brand-hi disabled:opacity-40'

function Bars({ title, rows }: { title: string; rows: { bits: string; p: number; note: string }[] }) {
  return (
    <div>
      <p className="mb-2 text-xs text-ink-subtle">{title}</p>
      <ul className="space-y-1">
        {rows.map((r) => (
          <li key={r.bits} className="group flex items-center gap-3 font-mono text-xs">
            <span className="shrink-0 text-ink-muted">|{r.bits}⟩</span>
            <span className="h-2 min-w-0 flex-1 overflow-hidden rounded-full bg-surface-3">
              <span className="block h-full rounded-full bg-cyan transition-[width] duration-500 group-hover:bg-brand-hi motion-reduce:transition-none" style={{ width: `${r.p * 100}%` }} />
            </span>
            <span className="tnum w-24 shrink-0 text-right text-ink-subtle">{r.note}</span>
          </li>
        ))}
      </ul>
    </div>
  )
}

function Result({ run }: { run: RunResult }) {
  if (!run.ok) return <p className="whitespace-pre-wrap font-mono text-sm text-bad">{run.error}</p>
  const shots = Object.entries(run.counts).sort((a, b) => b[1] - a[1]).slice(0, 16)
  const total = Object.values(run.counts).reduce((a, b) => a + b, 0)
  const states = run.states.slice(0, 16)
  return (
    <div className="grid gap-5 sm:grid-cols-2">
      <Bars title={`State${run.states_total > states.length ? ` (${states.length} of ${run.states_total})` : ''}`}
        rows={states.map((s) => ({ bits: s.bits, p: s.p, note: `${(s.p * 100).toFixed(1)}%` }))} />
      {total > 0 && <Bars title={`${total} shots`} rows={shots.map(([bits, c]) => ({ bits, p: c / total, note: `${c}×` }))} />}
    </div>
  )
}

function Grade({ grade }: { grade: CheckResult }) {
  const [hints, setHints] = useState(0)
  if (grade.error) return <p className="whitespace-pre-wrap font-mono text-sm text-bad">{grade.error}</p>
  return (
    <div>
      <p className={`font-medium ${grade.passed ? 'text-ok' : 'text-warn'}`}>
        {grade.passed ? '✓ Passed. Frame it.' : '✗ Not yet.'}
      </p>
      {grade.message && <pre className="mt-2 mb-0 overflow-x-auto whitespace-pre-wrap font-mono text-sm text-ink-muted">{grade.message}</pre>}
      {!grade.passed && (
        <>
          <ol className="mt-2 list-decimal space-y-1 pl-5 text-sm text-ink-muted">
            {grade.hints.slice(0, hints).map((h) => <li key={h}>{h}</li>)}
          </ol>
          {hints < grade.hints.length && (
            <button type="button" className={`${button} mt-2`} onClick={() => setHints(hints + 1)}>
              Hint {hints + 1} of {grade.hints.length}
            </button>
          )}
        </>
      )}
    </div>
  )
}

type Out = { kind: 'run'; value: RunResult; note?: string } | { kind: 'check'; value: CheckResult; at: number } | { kind: 'error'; text: string }

/** A circuit you can edit, run and (for an exercise) have graded, by CLIQ compiled to WebAssembly. */
export function Circuit({ id, code, label, solution, onPass }: {
  id: string; code: string; label: string; solution?: string; onPass?: () => void
}) {
  const initial = code.replace(/\n$/, '')
  const [src, setSrc] = useState(() => load(`code:${id}`, initial))
  const [out, setOut] = useState<Out | null>(null)
  const [busy, setBusy] = useState(false)
  const [show, setShow] = useState(false)
  const job = useRef<{ stop: () => void } | null>(null)
  const seed = useRef(0)

  const [building, setBuilding] = useState(false)
  const [picked, setPicked] = useState<number | null>(null)
  const [scroll, setScroll] = useState(0)
  const builder = useRef<BuilderHandle | null>(null)

  useEffect(() => () => job.current?.stop(), [])

  const edit = (v: string) => { setSrc(v); save(`code:${id}`, v) }

  // `quiet`: a run that follows the builder by itself, so the last result stays until the next one is there
  const go = async (kind: 'run' | 'check', text = src, quiet = false, note?: string) => {
    job.current?.stop()
    // the same seed while building, so that a measurement does not jump about between two clicks
    if (!quiet) seed.current += 1
    const mine = simulate(kind, text, seed.current)
    job.current = mine
    setBusy(!quiet)
    try {
      const value = await mine.done
      if (job.current !== mine) return
      if (kind === 'check') {
        const grade = value as CheckResult
        setOut({ kind, value: grade, at: seed.current })
        if (grade.passed) onPass?.()
      } else setOut({ kind, value: value as RunResult, note })
    } catch (e) {
      if (job.current === mine) setOut({ kind: 'error', text: (e as Error).message })
    }
    if (job.current === mine) setBusy(false)
  }

  return (
    <figure className="my-5 overflow-hidden rounded-xl border border-hairline bg-surface-1">
      <figcaption className="flex items-center justify-between gap-2 border-b border-hairline px-3 py-1.5 font-mono text-xs text-ink-subtle">
        <span className="truncate">{label}</span>
        <span className="flex shrink-0 items-center gap-2">
          <button type="button" aria-expanded={building} onClick={() => { setBuilding(!building); setPicked(null) }}
            className={`${button} min-h-10 px-2.5 font-sans text-cyan ${solution !== undefined && !building ? 'animate-[invite_1.8s_ease-out_3]' : ''}`}>
            <MousePointerClick size={14} aria-hidden /> {building ? 'Hide the gates' : 'Build by clicking'}
          </button>
          <CopyButton text={src} />
        </span>
      </figcaption>
      {building && (
        <div className="border-b border-hairline p-3 animate-in fade-in slide-in-from-top-2 duration-500 motion-reduce:animate-none">
          <Suspense fallback={<p className="text-sm text-ink-subtle">Fetching the gates…</p>}>
            <Builder handleRef={builder} value={src} onLine={setPicked}
              onEdit={(text, stepped) => { edit(text); if (!stepped) void go('run', text, true) }}
              onStep={(text, note) => void go('run', text, true, note)} />
          </Suspense>
        </div>
      )}
      <div className="relative">
        {picked !== null && (
          <div aria-hidden className="pointer-events-none absolute inset-x-0 overflow-hidden" style={{ top: 0, bottom: 0 }}>
            <div className="absolute inset-x-0 border-l-2 border-cyan bg-brand/20 transition-[top] duration-300" style={{ top: PAD + (picked - 1) * LINE - scroll, height: LINE }} />
          </div>
        )}
      <textarea
        aria-label={`Circuit ${label}`}
        value={src}
        onChange={(e) => { setPicked(null); edit(e.target.value) }}
        onScroll={(e) => setScroll(e.currentTarget.scrollTop)}
        onSelect={(e) => builder.current?.highlightLine(e.currentTarget.value.slice(0, e.currentTarget.selectionStart).split('\n').length)}
        onBlur={() => builder.current?.highlightLine(null)}
        onKeyDown={(e) => {
          const key = e.key.toLowerCase()
          if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) { e.preventDefault(); if (solution || !builder.current?.rerun()) void go(solution ? 'check' : 'run') }
          // the text's own undo does not know the builder's edits
          else if ((e.ctrlKey || e.metaKey) && (key === 'z' || key === 'y')) {
            const by = key === 'y' || e.shiftKey ? 1 : -1
            if (!builder.current?.ownsUndo()) return
            e.preventDefault()
            void builder.current[by < 0 ? 'undo' : 'redo']()
          }
        }}
        rows={Math.min(24, src.split('\n').length + 1)}
        spellCheck={false}
        autoCapitalize="off"
        autoCorrect="off"
        wrap="off"
        data-lenis-prevent
        className="relative block w-full resize-y bg-transparent p-4 font-mono text-sm leading-relaxed text-ink outline-none focus-visible:bg-surface-2"
      />
      </div>
      <div className="flex flex-wrap items-center gap-2 border-t border-hairline px-3 py-2">
        {solution !== undefined && <button type="button" className={primary} disabled={busy} onClick={() => go('check')}><Check size={14} aria-hidden /> Check</button>}
        <button type="button" className={solution === undefined ? primary : button} disabled={busy} onClick={() => { if (!builder.current?.rerun()) void go('run') }}><Play size={14} aria-hidden /> Run</button>
        {busy && <button type="button" className={button} onClick={() => { job.current?.stop() }}><Square size={14} aria-hidden /> Stop</button>}
        {src !== initial && <button type="button" className={button} onClick={() => { edit(initial); setOut(null) }}><RotateCcw size={14} aria-hidden /> Reset</button>}
        {solution !== undefined && (
          <button type="button" className={button} aria-expanded={show} onClick={() => setShow(!show)}>
            {show ? <EyeOff size={14} aria-hidden /> : <Eye size={14} aria-hidden />}
            {show ? 'Hide. You saw nothing.' : 'Solution (try first)'}
          </button>
        )}
      </div>
      <div aria-live="polite">
        {(busy || out) && (
          <div className="border-t border-hairline bg-canvas/60 p-4">
            {busy ? <p className="text-sm text-ink-subtle">Collapsing the wavefunction…</p>
              : out?.kind === 'run' ? <>{out.note && <p className="mt-0 mb-3 text-sm text-warn">{out.note}</p>}<Result run={out.value} /></>
              : out?.kind === 'check' ? <Grade key={out.at} grade={out.value} />
              : <p className="text-sm text-bad">{out?.text}</p>}
          </div>
        )}
      </div>
      {show && solution !== undefined && <div className="border-t border-hairline px-3"><Code code={solution} lang="cliq" label="solution" /></div>}
    </figure>
  )
}
