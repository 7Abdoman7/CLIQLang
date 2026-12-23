import type { ReactNode } from 'react'

/** Phones only: room above a heading where the particles draw the section's shape (QuantumField.tsx). */
export const Stage = ({ className = 'h-44' }: { className?: string }) => <div aria-hidden data-stage className={`md:hidden ${className}`} />

export function Section({ id, eyebrow, title, sub, children, className = '' }: {
  id?: string; eyebrow?: string; title?: ReactNode; sub?: ReactNode; children?: ReactNode; className?: string
}) {
  return (
    <section id={id} className={`relative mx-auto w-full max-w-[1200px] px-4 pb-14 pt-10 sm:px-6 md:py-24 ${className}`} aria-labelledby={id ? `${id}-h` : undefined}>
      <Stage />
      {(eyebrow || title) && (
        <header className="mb-8 max-w-3xl md:mb-14" data-reveal>
          {eyebrow && <p className="eyebrow mb-3">{eyebrow}</p>}
          {title && <h2 id={id ? `${id}-h` : undefined} className="display-lg">{title}</h2>}
          {sub && <p className="mt-4 text-lg text-ink-muted">{sub}</p>}
        </header>
      )}
      {children}
    </section>
  )
}

export function Chip({ children, tone = 'warn' }: { children: ReactNode; tone?: 'warn' | 'cyan' }) {
  const c = tone === 'warn' ? 'border-warn/40 text-warn bg-warn/5' : 'border-cyan/30 text-cyan bg-cyan/5'
  return <span className={`inline-block rounded-full border px-3 py-1 font-mono text-xs ${c}`}>{children}</span>
}
