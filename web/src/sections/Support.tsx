import { Coffee, Star } from 'lucide-react'
import { Section } from '@/components/Section'
import { Terminal, P, Q } from '@/components/Terminal'
import { LINKS } from '@/lib/links'

const outcomes: [string, string, string][] = [
  ['|a coffee⟩', 'Becomes commits', 'The conversion is unitary. Nothing is lost except sleep.'],
  ['|a larger coffee⟩', 'Becomes the same commits', 'Typed noticeably faster.'],
  ['|nothing⟩', 'Also a valid state', 'CLIQ still works. It does not know, and it will not bring it up.'],
]

export function Support() {
  return (
    <Section id="support" eyebrow="Support me" title="CLIQ is free. The coffee is not." sub="If CLIQ saved you an evening, you can send me a small thank-you on PayPal. You get nothing in return except a warm feeling, which has not been benchmarked.">
      <div className="grid items-start gap-6 lg:grid-cols-2">
        <div className="min-w-0">
          <Terminal title="not a real command"><P>measure [your_wallet]</P>{'\n'}<Q>|support⟩   0.7071{'\n'}|scroll on⟩ 0.7071</Q>{'\n'}<span className="text-ink-subtle"># both outcomes are fine.{'\n'}# one of them is coffee.</span></Terminal>
          <div className="mt-6 flex flex-wrap gap-3">
            <a href={LINKS.support} target="_blank" rel="noopener" data-magnetic className="btn-shine inline-flex items-center gap-2 rounded-lg bg-brand px-5 py-3 font-medium text-white transition-colors hover:bg-brand-hi"><Coffee size={16} aria-hidden /> Support me on PayPal</a>
            <a href={LINKS.repo} data-magnetic className="inline-flex items-center gap-2 rounded-lg border border-hairline-strong bg-canvas/60 px-5 py-3 font-medium text-ink-muted transition-colors hover:text-ink"><Star size={16} aria-hidden /> Or star it, for $0.00</a>
          </div>
          <p className="mt-4 text-sm text-ink-subtle">PayPal will show the name Abdelrahman Abdelkareem. That is also me, measured in a different basis.</p>
        </div>
        <ul data-stagger className="grid gap-3">
          {outcomes.map(([ket, title, text]) => (
            <li key={ket} className="panel p-5">
              <p className="font-mono text-sm text-cyan">{ket}</p>
              <p className="mt-1 font-medium">{title}</p>
              <p className="mt-1 text-sm text-ink-muted">{text}</p>
            </li>
          ))}
        </ul>
      </div>
    </Section>
  )
}
