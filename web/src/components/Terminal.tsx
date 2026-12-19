import type { ReactNode } from 'react'

export function Terminal({ title = 'cliq', children, className = '' }: { title?: string; children: ReactNode; className?: string }) {
  return (
    <div className={`panel overflow-hidden ${className}`}>
      <div className="flex items-center gap-2 border-b border-hairline bg-surface-2 px-4 py-2.5">
        <span className="size-2.5 rounded-full bg-hairline-strong" />
        <span className="size-2.5 rounded-full bg-hairline-strong" />
        <span className="size-2.5 rounded-full bg-hairline-strong" />
        <span className="ml-2 font-mono text-xs text-ink-subtle">{title}</span>
      </div>
      <pre className="m-0 overflow-x-auto p-4 font-mono text-[13px] leading-relaxed text-ink-muted sm:text-sm">{children}</pre>
    </div>
  )
}

export const P = ({ children }: { children: ReactNode }) => (
  <span><span className="text-ink-subtle select-none">$ </span><span className="text-ink">{children}</span></span>
)
export const C = ({ children }: { children: ReactNode }) => <span className="text-ink-subtle">{children}</span>
export const Q = ({ children }: { children: ReactNode }) => <span className="text-cyan">{children}</span>
