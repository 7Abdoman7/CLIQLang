import { Star } from 'lucide-react'
import { PixelQ } from '@/components/Logo'
import { Terminal, P, Q } from '@/components/Terminal'
import { LINKS } from '@/lib/links'
import { scrollToId } from '@/lib/smoothScroll'

export function FinalCta() {
  return (
    <section className="relative isolate overflow-hidden border-t border-hairline px-4 py-24 text-center sm:py-32" aria-labelledby="cta-h">
      <PixelQ className="pointer-events-none absolute left-1/2 top-1/2 -z-10 size-[min(80vw,520px)] -translate-x-1/2 -translate-y-1/2 opacity-[0.07]" />
      <h2 id="cta-h" className="display-lg mx-auto max-w-3xl">Act now. Or do not. Superposition.</h2>
      <p className="mt-4 text-lg text-ink-muted">CLIQ is free, MIT, and one binary away.</p>
      <div className="mt-8 flex flex-wrap justify-center gap-3">
        <a href="#install" onClick={(e) => { e.preventDefault(); scrollToId('install') }} className="rounded-lg bg-brand px-5 py-3 font-medium text-white transition-colors hover:bg-brand-hi">Install</a>
        <a href={LINKS.repo} className="inline-flex items-center gap-2 rounded-lg border border-hairline-strong px-5 py-3 font-medium text-ink-muted transition-colors hover:text-ink"><Star size={16} aria-hidden /> Star on GitHub</a>
      </div>
      <div className="mx-auto mt-10 max-w-md text-left">
        <Terminal title="one last time"><P>pip install cliq-lang</P>{'\n'}<P>cliq bell.cliq</P>{'\n'}<Q>|00⟩ 0.7071   |11⟩ 0.7071</Q>{'\n'}<span className="text-ink caret">cliq&gt; </span></Terminal>
      </div>
    </section>
  )
}
