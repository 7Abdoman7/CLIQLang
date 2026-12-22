import { useEffect, useState } from 'react'
import { Check, ChevronLeft, ChevronRight } from 'lucide-react'
import { scrollToTop } from '@/lib/smoothScroll'
import { Circuit } from './Circuit'
import { chapters, href, pages } from './data'
import { Prose } from './Prose'
import { load, save } from './store'

const exerciseCount = pages.reduce((n, p) => n + p.lesson.exercises.length, 0)

function Contents({ current, read }: { current: string; read: string[] }) {
  const open = current.split('/')[0]
  return (
    <ol className="space-y-0.5">
      {chapters.map((c) => {
        const all = c.lessons.every((l) => read.includes(`${c.slug}/${l.slug}`))
        return (
          <li key={c.slug}>
            <a href={href(c.slug)} className={`flex items-center gap-2.5 rounded-lg px-3 py-2 text-sm transition-colors ${c.slug === open ? 'bg-surface-2 text-ink' : 'text-ink-muted hover:bg-surface-1 hover:text-ink'}`}>
              <span className="tnum w-5 shrink-0 font-mono text-xs text-ink-subtle">
                {all ? <Check size={14} className="text-ok" aria-label="Read" /> : c.number}
              </span>
              {c.title}
            </a>
            {c.slug === open && (
              <ol className="my-1 ml-5 border-l border-hairline">
                {c.lessons.map((l) => {
                  const id = `${c.slug}/${l.slug}`
                  return (
                    <li key={l.slug}>
                      <a href={href(id)} aria-current={id === current ? 'page' : undefined}
                        className={`-ml-px flex items-center justify-between gap-2 border-l py-1.5 pr-2 pl-4 text-sm transition-colors ${id === current ? 'border-cyan text-ink' : 'border-transparent text-ink-subtle hover:text-ink'}`}>
                        {l.title}
                        {read.includes(id) && <Check size={12} className="shrink-0 text-ok" aria-label="Read" />}
                      </a>
                    </li>
                  )
                })}
              </ol>
            )}
          </li>
        )
      })}
    </ol>
  )
}

export function Book({ path }: { path: string }) {
  // `<chapter>` alone means its first lesson; anything unknown means the first page
  const index = Math.max(0, pages.findIndex((p) => p.id === path || p.chapter.slug === path))
  const { chapter, lesson, id } = pages[index]
  const prev = pages[index - 1]
  const next = pages[index + 1]
  const [read, setRead] = useState(() => load<string[]>('read', []))
  const [solved, setSolved] = useState(() => load<string[]>('solved', []))
  const [menu, setMenu] = useState(false)

  useEffect(() => {
    const title = document.title
    document.title = `${lesson.title} · Learn CLIQ`
    scrollToTop()
    return () => { document.title = title }
  }, [id, lesson.title])

  const markRead = () => {
    if (read.includes(id)) return
    save('read', [...read, id])
    setRead([...read, id])
  }
  const pass = (exercise: string) => setSolved((old) => {
    if (old.includes(exercise)) return old
    save('solved', [...old, exercise])
    return [...old, exercise]
  })
  const done = pages.filter((p) => read.includes(p.id)).length

  return (
    <div className="mx-auto grid min-h-svh w-full max-w-[1200px] content-start gap-8 px-4 pt-20 pb-20 sm:px-6 lg:grid-cols-[270px_minmax(0,1fr)]">
      <aside data-lenis-prevent className="lg:sticky lg:top-20 lg:max-h-[calc(100svh-6rem)] lg:self-start lg:overflow-y-auto">
        <p className="eyebrow mb-2">Learn: the guide book</p>
        <div className="mb-1 h-1 overflow-hidden rounded-full bg-surface-3" role="progressbar" aria-label="Lessons read" aria-valuemin={0} aria-valuemax={pages.length} aria-valuenow={done}>
          <div className="h-full bg-cyan transition-[width] duration-500" style={{ width: `${(done / pages.length) * 100}%` }} />
        </div>
        <p className="mb-4 text-xs text-ink-subtle">
          {done} of {pages.length} lessons read · {solved.length} of {exerciseCount} exercises passed
        </p>
        <button type="button" className="panel w-full px-4 py-2 text-left text-sm lg:hidden" aria-expanded={menu} onClick={() => setMenu(!menu)}>
          {menu ? 'Close contents' : 'Contents'}
        </button>
        <nav aria-label="Lessons" onClick={(e) => { if ((e.target as Element).closest('a')) setMenu(false) }} className={`${menu ? 'mt-2 block' : 'hidden'} lg:block`}><Contents current={id} read={read} /></nav>
      </aside>

      <article key={id} className="min-w-0 animate-in fade-in slide-in-from-bottom-2 duration-500 motion-reduce:animate-none">
        <p className="eyebrow mb-3">{chapter.number ? `Chapter ${chapter.number} · ${chapter.title}` : 'Before chapter 1'}</p>
        <h1 className="display-md mb-6">{lesson.title}</h1>
        <Prose id={id} body={lesson.body} />

        {lesson.exercises.map((ex) => (
          <section key={ex.id} className="mt-8" aria-label={`Exercise ${ex.id}`}>
            <h2 className="flex items-center gap-2 font-mono text-sm text-cyan">
              Exercise {ex.id}
              {solved.includes(ex.id) && <span className="flex items-center gap-1 text-ok"><Check size={14} aria-hidden /> passed</span>}
            </h2>
            <Circuit id={`exercise:${ex.id}`} code={ex.starter} label={ex.file} solution={ex.solution} onPass={() => pass(ex.id)} />
          </section>
        ))}

        <div className="mt-12 flex flex-wrap items-center justify-between gap-3 border-t border-hairline pt-6">
          {prev ? <a href={href(prev.id)} className="inline-flex items-center gap-1 text-sm text-ink-muted hover:text-ink"><ChevronLeft size={16} aria-hidden />{prev.lesson.title}</a> : <span />}
          {next ? (
            <a href={href(next.id)} onClick={markRead} className="inline-flex items-center gap-1 rounded-lg bg-brand px-4 py-2 text-sm font-medium text-white hover:bg-brand-hi">
              Next: {next.lesson.title}<ChevronRight size={16} aria-hidden />
            </a>
          ) : (
            <button type="button" onClick={markRead} className="rounded-lg bg-brand px-4 py-2 text-sm font-medium text-white hover:bg-brand-hi">
              {read.includes(id) ? 'Finished. You are now legally uncertain.' : 'Finish the book'}
            </button>
          )}
        </div>
      </article>
    </div>
  )
}

export default Book
