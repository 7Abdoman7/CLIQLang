import { useEffect, useRef, useState } from 'react'
import { ChevronLeft, ChevronRight } from 'lucide-react'
import { Prose } from '@/book/Prose'
import { REPO } from '@/lib/links'
import { glideTo, jumpTo } from '@/lib/smoothScroll'
import data from './walkthrough.json'

const { chapters, intro } = data
const href = (slug: string) => `#/walkthrough/${slug}`
/** Room for the floating bar above a heading. */
const GAP = 96

/** Links in the walkthrough are relative to docs/. Its own headings and the guide book stay on the site. */
function resolve(link: string): string {
  if (/^(https?:|mailto:)/.test(link)) return link
  if (link.startsWith('#')) return href(link.slice(1))
  if (/book\/README\.md$/.test(link)) return '#/learn'
  const url = new URL(link, `${REPO}/blob/main/docs/`).href
  return url.endsWith('/') ? url.replace('/blob/', '/tree/') : url
}

/** `docs/WALKTHROUGH.md`, a chapter at a time. `path` is the GitHub anchor of a chapter or of a section in one. */
export function Walkthrough({ path }: { path: string }) {
  const index = Math.max(0, chapters.findIndex((c) => c.slug === path || c.sections.some((s) => s.slug === path)))
  const chapter = chapters[index]
  const prev = chapters[index - 1]
  const next = chapters[index + 1]
  const [at, setAt] = useState('')
  const [menu, setMenu] = useState(false)
  const drawn = useRef('')

  useEffect(() => {
    const title = document.title
    document.title = `${chapter.title} · CLIQ walkthrough`
    return () => { document.title = title }
  }, [chapter])

  // a new chapter starts at its top (or at the section asked for); a section of this one is a short ride
  useEffect(() => {
    const section = path === chapter.slug ? null : document.getElementById(path)
    if (drawn.current !== chapter.slug) jumpTo(section, GAP)
    else if (section) glideTo(section, GAP)
    else glideTo(document.body)
    drawn.current = chapter.slug
  }, [path, chapter])

  // the section being read
  useEffect(() => {
    let frame = 0
    const read = () => {
      frame = 0
      let now = ''
      for (const s of chapter.sections) {
        const top = document.getElementById(s.slug)?.getBoundingClientRect().top
        if (top !== undefined && top <= window.innerHeight * 0.3) now = s.slug
      }
      setAt(now)
    }
    const queue = () => { frame ||= requestAnimationFrame(read) }
    queue()
    window.addEventListener('scroll', queue, { passive: true })
    return () => { cancelAnimationFrame(frame); window.removeEventListener('scroll', queue) }
  }, [chapter])

  return (
    <div className="mx-auto grid min-h-svh w-full max-w-[1200px] content-start gap-8 px-4 pt-24 pb-20 sm:px-6 lg:grid-cols-[270px_minmax(0,1fr)]">
      <aside data-lenis-prevent className="lg:sticky lg:top-24 lg:max-h-[calc(100svh-7rem)] lg:self-start lg:overflow-y-auto">
        <p className="eyebrow mb-2">The walkthrough</p>
        <p className="mb-4 text-xs text-ink-subtle">
          {chapters.length} chapters: every gate, command and option. Want exercises instead? <a className="text-ink underline underline-offset-4" href="#/learn">The guide book</a> has them.
        </p>
        <button type="button" className="panel w-full px-4 py-2 text-left text-sm lg:hidden" aria-expanded={menu} onClick={() => setMenu(!menu)}>
          {menu ? 'Close contents' : 'Contents'}
        </button>
        <nav aria-label="Chapters" onClick={(e) => { if ((e.target as Element).closest('a')) setMenu(false) }} className={`${menu ? 'mt-2 block' : 'hidden'} lg:block`}>
          <ol className="space-y-0.5">
            {chapters.map((c) => (
              <li key={c.slug}>
                <a href={href(c.slug)} aria-current={c === chapter ? 'page' : undefined} className={`flex items-baseline gap-2.5 rounded-lg px-3 py-2 text-sm transition-colors ${c === chapter ? 'bg-surface-2 text-ink' : 'text-ink-muted hover:bg-surface-1 hover:text-ink'}`}>
                  <span className="tnum w-5 shrink-0 font-mono text-xs text-ink-subtle">{c.number}</span>
                  {c.title}
                </a>
                {c === chapter && c.sections.length > 0 && (
                  <ol className="my-1 ml-5 border-l border-hairline">
                    {c.sections.map((s) => (
                      <li key={s.slug}>
                        <a href={href(s.slug)} onClick={() => { if (path === s.slug) glideTo(document.getElementById(s.slug)!, GAP) }} aria-current={s.slug === at ? 'location' : undefined}
                          className={`-ml-px block border-l py-1.5 pr-2 pl-4 text-sm transition-colors ${s.slug === at ? 'border-cyan text-ink' : 'border-transparent text-ink-subtle hover:text-ink'}`}>
                          {s.title}
                        </a>
                      </li>
                    ))}
                  </ol>
                )}
              </li>
            ))}
          </ol>
        </nav>
      </aside>

      <article key={chapter.slug} className="min-w-0 animate-in fade-in slide-in-from-bottom-2 duration-500 motion-reduce:animate-none">
        <p className="eyebrow mb-3">Chapter {chapter.number} of {chapters.length}</p>
        <h1 className="display-md mb-6">{chapter.title}</h1>
        {index === 0 && <Prose id="walkthrough:intro" body={intro} resolve={resolve} />}
        <Prose id={`walkthrough:${chapter.slug}`} body={chapter.body} resolve={resolve} />

        <div className="mt-12 flex flex-wrap items-center justify-between gap-3 border-t border-hairline pt-6">
          {prev ? <a href={href(prev.slug)} className="inline-flex items-center gap-1 text-sm text-ink-muted hover:text-ink"><ChevronLeft size={16} aria-hidden />{prev.title}</a> : <span />}
          <a href={next ? href(next.slug) : '#/learn'} className="inline-flex items-center gap-1 rounded-lg bg-brand px-4 py-2 text-sm font-medium text-white hover:bg-brand-hi">
            {next ? `Next: ${next.title}` : 'Now practise: the guide book'}<ChevronRight size={16} aria-hidden />
          </a>
        </div>
      </article>
    </div>
  )
}

export default Walkthrough
