export type Metric = 'process' | 'sim' | 'rss'
export const METRICS: { id: Metric; label: string }[] = [
  { id: 'process', label: 'Whole process' },
  { id: 'sim', label: 'Simulation only' },
  { id: 'rss', label: 'Peak memory' },
]
export const fmtTime = (s: number) =>
  s >= 10 ? `${s.toFixed(1)} s` : s >= 0.1 ? `${s.toFixed(2)} s` : s >= 0.001 ? `${(s * 1000).toFixed(s >= 0.01 ? 0 : 1)} ms` : `${Math.max(1, Math.round(s * 1e6))} µs`
export const fmtValue = (m: Metric, v: number | null) => (v === null ? 'not timed' : m === 'rss' ? `${Math.round(v)} MB` : fmtTime(v))
