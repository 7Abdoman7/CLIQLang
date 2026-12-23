import { Section } from '@/components/Section'
import { useDeck } from '@/lib/useDeck'

const quotes = [
  ['I replaced a 400-MB environment with one binary. My laptop is humming a different tune.', 'Dr. Ada Lovelace-Adjacent, Senior Qubit Whisperer'],
  ['I ran the Bell circuit 1,000 times and got 00 and 11 and nothing else. Spooky. I checked it was not a bug. It is physics.', 'A Very Suspicious Physicist'],
  ['My tests went from minutes to seconds, so I have had to find new reasons to take coffee breaks.', 'Benchmark-Enjoyer, Probably Overclocked'],
  ['Schrödinger\'s cat read the docs. Is it fine? We cannot tell until we open the file.', 'The Cat'],
  ['I tried to get a quantum advantage. I got a pull request instead.', 'A Hopeful Contributor'],
  ['Finally, a language where the error messages tell me the line. I cried, and also measured.', 'An Engineer Who Has Seen Things'],
]

export function Quotes() {
  const deck = useDeck<HTMLUListElement>()
  return (
    <Section id="quotes" eyebrow="What people are definitely saying" title="Testimonials. All of them fiction." sub="No real people or companies were quoted. Several cats were.">
      <ul ref={deck.ref} data-stagger className="deck gap-4 md:grid md:grid-cols-2 lg:grid-cols-3">
        {quotes.map(([q, who], i) => (
          <li key={who} data-tilt data-on={i === deck.at} className="panel relative flex flex-col gap-4 p-6 transition-colors hover:border-hairline-strong">
            <span className="stamp absolute right-4 top-4 rotate-3 rounded border border-warn/50 px-2 py-0.5 font-mono text-[10px] tracking-widest text-warn">FICTIONAL</span>
            <blockquote className="m-0 pt-7 text-ink-muted">“{q}”</blockquote>
            <p className="mt-auto text-sm text-ink-subtle">{who}</p>
          </li>
        ))}
      </ul>
      <div className="mt-3 flex justify-center md:hidden" role="group" aria-label="Choose a testimonial">
        {quotes.map(([, who], i) => (
          <button key={who} type="button" aria-label={who} aria-current={i === deck.at} onClick={() => deck.go(i)} className="flex h-10 items-center px-1.5">
            <span className={`h-1.5 rounded-full transition-all duration-300 ${i === deck.at ? 'w-6 bg-cyan' : 'w-1.5 bg-hairline-strong'}`} />
          </button>
        ))}
      </div>
    </Section>
  )
}
