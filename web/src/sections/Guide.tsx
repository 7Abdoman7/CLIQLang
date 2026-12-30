import { useState } from 'react'
import { ArrowRight, Check } from 'lucide-react'
import { Circuit } from '@/book/Circuit'
import outline from '@/book/outline.json'
import { load, save } from '@/book/store'
import facts from '@/data/facts.json'
import { preload } from '@/lib/pages'
import { Stage } from '@/components/Section'

const { chapters, first } = outline
const lessons = chapters.flatMap((c) => c.lessons.map((l) => ({ id: `${c.slug}/${l.slug}`, title: l.title })))
const numbered = chapters.filter((c) => c.number > 0)

/** The guide book, on the landing page: its first exercise, ready to be solved, and the way through the chapters. */
export function Guide() {
  const [read] = useState(() => load<string[]>('read', []))
  const [solved, setSolved] = useState(() => load<string[]>('solved', []))
  const next = lessons.find((l) => !read.includes(l.id))
  const started = read.length > 0
  const pass = () => {
    if (solved.includes(first.id)) return
    const now = [...load<string[]>('solved', []), first.id]
    save('solved', now)
    setSolved(now)
  }
  const go = started && next ? { href: `#/learn/${next.id}`, label: `Continue: ${next.title}` }
    : solved.includes(first.id) ? { href: `#/learn/${numbered[0].slug}`, label: 'You passed. On to chapter 1' }
    : { href: '#/learn', label: 'Start the guide book' }

  return (
    <section id="guide" aria-labelledby="guide-h" className="relative mx-auto w-full max-w-[1200px] px-4 pb-14 pt-10 sm:px-6 md:py-24">
      <Stage />
      <div className="accent-panel p-5 sm:p-8 lg:p-12">
        <div className="grid items-center gap-8 lg:grid-cols-2 lg:gap-12">
          <div data-reveal>
            <h2 id="guide-h" className="display-lg">Learn quantum by doing it wrong first.</h2>
            <p className="mt-5 max-w-lg text-lg">
              The guide book goes from one qubit to VQE in {facts.chapters} chapters and {facts.exercises} exercises. You write the circuit, or click and drag its gates into place. CLIQ grades it here, in your browser, and gives hints. No physics degree is checked at the door.
            </p>
            <a href={go.href} onPointerEnter={() => preload('learn')} data-magnetic className="btn-shine mt-7 inline-flex items-center gap-2 rounded-lg bg-white px-5 py-3 font-medium text-brand">
              {go.label} <ArrowRight size={16} aria-hidden />
            </a>
          </div>
          <div className="min-w-0">
            <p className="font-medium">Exercise {first.id}. One gate. Go on.</p>
            <Circuit id={`exercise:${first.id}`} code={first.starter} label={first.file} solution={first.solution} onPass={pass} />
          </div>
        </div>

        {/* the chapters, as gates on one wire */}
        <ol data-stagger className="wire chapters mt-6 grid gap-x-2 gap-y-1 sm:grid-cols-2 lg:mt-10 lg:grid-cols-11">
          {numbered.map((c) => {
            const done = c.lessons.every((l) => read.includes(`${c.slug}/${l.slug}`))
            return (
              <li key={c.slug}>
                <a href={`#/learn/${c.slug}`} className="group flex items-center gap-3 rounded-lg py-1.5 text-sm lg:flex-col lg:items-start lg:text-[0.8125rem] lg:leading-snug">
                  <span className="tnum relative inline-flex size-10 shrink-0 items-center justify-center rounded-md bg-white font-mono font-semibold text-brand transition-transform duration-300 group-hover:-translate-y-1">
                    {done ? <Check size={18} aria-label={`Chapter ${c.number}, read`} /> : c.number}
                  </span>
                  <span className="underline-offset-4 group-hover:underline">{c.title}</span>
                </a>
              </li>
            )
          })}
        </ol>
      </div>
    </section>
  )
}
