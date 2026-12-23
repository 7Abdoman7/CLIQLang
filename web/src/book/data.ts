import data from './book.json'
import { REPO } from '@/lib/links'

export type Exercise = { id: string; file: string; starter: string; solution: string }
export type Lesson = { slug: string; title: string; body: string; exercises: Exercise[] }
export type Chapter = { slug: string; number: number; title: string; lessons: Lesson[] }

export const chapters: Chapter[] = data
export const pages = chapters.flatMap((chapter) =>
  chapter.lessons.map((lesson) => ({ chapter, lesson, id: `${chapter.slug}/${lesson.slug}` })),
)
export const href = (id: string) => `#/learn/${id}`

/** Links in the book are relative to book/. Chapters stay on the site; so does the walkthrough; everything else opens on GitHub. */
export function resolveLink(link: string): string {
  if (/^(https?:|mailto:)/.test(link)) return link
  const chapter = link.match(/^(\d\d-[\w-]+)\.md/)
  if (chapter) return `#/learn/${chapter[1]}`
  if (link.startsWith('README.md')) return '#/learn'
  const guide = link.match(/WALKTHROUGH\.md(?:#(.*))?$/)
  if (guide) return `#/walkthrough${guide[1] ? `/${guide[1]}` : ''}`
  const url = new URL(link, `${REPO}/blob/main/book/`).href
  return url.endsWith('/') ? url.replace('/blob/', '/tree/') : url
}
