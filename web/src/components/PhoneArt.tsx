import type { ReactNode } from 'react'

/**
 * Small moving pictures for the feature cards on phones, where the cards are one size and lie on a pile
 * (`[data-stack]` in PageMotion.tsx). Decoration: the text beside them says the same. The movement is in
 * index.css (`.art`), so it stops with the rest of the page's motion.
 */
const Art = ({ children, height = 110 }: { children: ReactNode; height?: number }) => (
  <svg aria-hidden viewBox={`0 0 300 ${height}`} className="art mt-auto w-full pt-2 md:hidden" fontFamily="var(--font-mono)" fontSize="13" textAnchor="middle">{children}</svg>
)
const Box = ({ x, y, w = 34, label, on = false }: { x: number; y: number; w?: number; label: string; on?: boolean }) => (
  <g>
    <rect x={x - w / 2} y={y - 17} width={w} height="34" rx="7" fill={on ? '#2563eb' : '#18191a'} stroke={on ? 'none' : '#34343a'} />
    <text x={x} y={y + 5} fill={on ? '#fff' : '#d0d6e0'}>{label}</text>
  </g>
)

/** A playhead that goes through the gates, and back. */
export const StepArt = () => (
  <Art>
    {[32, 82].map((y) => <line key={y} x1="0" x2="300" y1={y} y2={y} stroke="#34343a" strokeWidth="2" />)}
    <Box x={60} y={32} label="H" on />
    <line x1="150" x2="150" y1="32" y2="82" stroke="#7dd3fc" strokeWidth="2" />
    <circle cx="150" cy="32" r="6" fill="#7dd3fc" />
    <circle cx="150" cy="82" r="13" fill="#0f1011" stroke="#7dd3fc" strokeWidth="2" />
    <path d="M150 69v26M137 82h26" stroke="#7dd3fc" strokeWidth="2" />
    <Box x={240} y={82} label="Rz" on />
    <g className="art-play">
      <line x1="14" x2="14" y1="4" y2="106" stroke="#f7f8f8" strokeWidth="2" />
      <path d="M7 0h14l-7 9z" fill="#f7f8f8" />
    </g>
  </Art>
)

/** The four ways to hold a state, taking turns. */
export const BackendArt = () => (
  <Art height={96}>
    {['state vector', 'density', 'stabilizer', 'MPS'].map((l, i) => (
      <g key={l} transform={`translate(${(i % 2) * 154} ${Math.floor(i / 2) * 50})`}>
        <rect width="146" height="42" rx="9" fill="#18191a" stroke="#34343a" />
        <rect className="art-turn" style={{ animationDelay: `${i * 1.2}s` }} width="146" height="42" rx="9" fill="#2563eb" opacity={i ? 0 : 1} />
        <text x="73" y="26" fill="#f7f8f8">{l}</text>
      </g>
    ))}
  </Art>
)

/** An energy going down until there is no more down. */
export const VqeArt = () => {
  const curve = 'M6 12C40 14 46 62 82 60S122 84 158 86 232 94 294 94'
  return (
    <Art>
      <line x1="6" x2="294" y1="98" y2="98" stroke="#f5b544" strokeDasharray="4 5" opacity="0.7" />
      <path d={curve} fill="none" stroke="#34343a" strokeWidth="3" strokeLinecap="round" />
      <path className="art-draw" pathLength={1} d={curve} fill="none" stroke="#7dd3fc" strokeWidth="3" strokeLinecap="round" />
      <text x="294" y="20" textAnchor="end" fill="#8a8f98">energy</text>
    </Art>
  )
}

/** Formats that go in and come out. */
export const FormatsArt = () => (
  <Art>
    {[20, 55, 90].map((y) => (
      <g key={y} fill="none" stroke="#34343a" strokeWidth="2">
        <path d={`M84 ${y}C110 ${y} 104 55 128 55M172 55C196 55 190 ${y} 216 ${y}`} />
        <path className="art-flow" stroke="#7dd3fc" d={`M84 ${y}C110 ${y} 104 55 128 55M172 55C196 55 190 ${y} 216 ${y}`} />
      </g>
    ))}
    {['QASM 2', 'QASM 3', '.cliq'].map((l, i) => <Box key={l} x={42} y={20 + i * 35} w={80} label={l} />)}
    {['QASM 2', 'QASM 3', '--json'].map((l, i) => <Box key={l} x={258} y={20 + i * 35} w={80} label={l} />)}
    <Box x={150} y={55} w={54} label="cliq" on />
  </Art>
)

/** The chapters, read one after another. */
export const ChaptersArt = ({ count }: { count: number }) => (
  <Art height={60}>
    <line x1="0" x2="300" y1="30" y2="30" stroke="#34343a" strokeWidth="2" />
    {Array.from({ length: count }, (_, i) => {
      const x = 12 + (i * 276) / (count - 1)
      return (
        <g key={i} fontSize="11">
          <rect x={x - 11} y="19" width="22" height="22" rx="5" fill="#18191a" stroke="#34343a" />
          <rect className="art-read" style={{ animationDelay: `${i * 0.3}s` }} x={x - 11} y="19" width="22" height="22" rx="5" fill="#2563eb" />
          <text x={x} y="34" fill="#f7f8f8">{i + 1}</text>
        </g>
      )
    })}
  </Art>
)

/** Cases being replayed: a light that passes over all of them. */
export const CasesArt = () => (
  <Art height={84}>
    {Array.from({ length: 96 }, (_, i) => {
      const c = i % 16
      const r = Math.floor(i / 16)
      return <rect key={i} className="art-case" style={{ animationDelay: `${(c + r) * 0.09}s` }} x={c * 19} y={r * 14} width="13" height="8" rx="2.5" fill="#7dd3fc" />
    })}
  </Art>
)
