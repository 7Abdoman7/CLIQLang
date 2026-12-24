import { Star } from 'lucide-react'
import { Stage } from '@/components/Section'
import { Terminal, P, Q } from '@/components/Terminal'
import { LINKS } from '@/lib/links'
import { scrollToId } from '@/lib/smoothScroll'

export function FinalCta() {
  return (
    <section id="cta" className="relative mx-auto w-full max-w-[1200px] px-4 pb-16 pt-10 text-center sm:px-6 md:py-24" aria-labelledby="cta-h">
      <Stage className="mb-6 h-44" />
      <div className="accent-panel px-5 py-14 sm:px-8 sm:py-20">
      <div data-reveal>
        <h2 id="cta-h" className="display-lg mx-auto max-w-3xl">Act now. Or do not. Superposition.</h2>
        <p className="mt-4 text-lg">CLIQ is free, MIT, and one binary away.</p>
      </div>
      <div className="mt-8 flex flex-wrap justify-center gap-3">
        <a href="#install" onClick={(e) => { e.preventDefault(); scrollToId('install') }} data-magnetic className="btn-shine rounded-lg bg-white px-5 py-3 font-medium text-brand">Install</a>
        <a href={LINKS.repo} data-magnetic className="inline-flex items-center gap-2 rounded-lg border border-white/60 px-5 py-3 font-medium transition-colors hover:border-white"><Star size={16} aria-hidden /> Star on GitHub</a>
      </div>
      <div className="mx-auto mt-10 max-w-md text-left text-ink">
        <Terminal title="one last time"><P>cliq bell.cliq</P>{'\n'}<span className="text-ink">cliq&gt; run</span>{'\n'}<Q>|00⟩ 0.7071   |11⟩ 0.7071</Q>{'\n'}<span className="text-ink caret">cliq&gt; </span></Terminal>
      </div>
      </div>
    </section>
  )
}
