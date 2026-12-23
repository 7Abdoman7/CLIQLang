// Splits book/*.md into lessons (one per `##` section) for the Learn tab, and writes src/book/book.json.
// The JSON is committed, so web/ still builds on its own (Vercel); without ../book it is kept as it is.
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const web = path.join(path.dirname(fileURLToPath(import.meta.url)), '..')
const book = path.join(web, '..', 'book')
const out = path.join(web, 'src', 'book', 'book.json')

if (!fs.existsSync(book)) {
  console.log('gen-book: no ../book, keeping the committed book.json')
  process.exit(0)
}

const read = (file) => fs.readFileSync(file, 'utf8').replace(/\r\n/g, '\n')
const slugify = (s) => s.toLowerCase().replace(/`/g, '').replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '')

/** Cuts at `## ` headings, ignoring the ones inside code fences. */
function split(md) {
  const parts = [{ title: '', lines: [] }]
  let fenced = false
  for (const line of md.split('\n')) {
    if (line.startsWith('```')) fenced = !fenced
    if (!fenced && line.startsWith('## ')) parts.push({ title: line.slice(3).trim(), lines: [] })
    else parts.at(-1).lines.push(line)
  }
  return parts.map((p) => ({ title: p.title, body: p.lines.join('\n').trim() }))
}

function exercisesOf(chapter) {
  const dir = path.join(book, 'exercises', chapter)
  if (!fs.existsSync(dir)) return []
  return fs.readdirSync(dir)
    .filter((f) => f.endsWith('.cliq'))
    .sort((a, b) => a.localeCompare(b, 'en', { numeric: true }))
    .map((file) => ({
      id: file.split('-')[0],
      file,
      starter: read(path.join(dir, file)),
      solution: read(path.join(book, 'solutions', chapter, file)),
    }))
}

const chapters = fs.readdirSync(book)
  .filter((f) => f === 'README.md' || /^\d\d-.*\.md$/.test(f))
  .map((file) => {
    const name = file.replace(/\.md$/, '')
    const intro = name === 'README'
    const md = read(path.join(book, file))
    const heading = md.match(/^# (.*)$/m)?.[1] ?? name
    // the page draws the title and the previous/next links itself
    const body = md
      .replace(/^# .*\n+/, '')
      .replace(/^\[Contents\]\(README\.md\).*\n+/m, '')
      .replace(/\n---\n+\[[^\n]*\n*$/, '\n')
      // "you can also take the course on the website": the reader is there
      .replace(/^You can also (?:.+\n)*?.*\]\(https:\/\/cliqlang\.org\/.*\n+/m, '')
    const [lead, ...sections] = split(body)
    // the chapter's opening paragraph is read with its first section
    if (lead.body && sections.length) sections[0].body = `${lead.body}\n\n${sections[0].body}`
    const exercises = exercisesOf(name)
    const lessons = sections.map((s) => {
      const title = s.title.replace(/^\d+\.\d+\s+/, '').replace(/`/g, '')
      return { slug: slugify(title), title, body: s.body, exercises: title === 'Exercises' ? exercises : [] }
    })
    if (exercises.length && !lessons.some((l) => l.exercises.length)) {
      lessons.push({ slug: 'exercises', title: 'Exercises', body: '', exercises })
    }
    return {
      slug: intro ? 'start' : name,
      number: intro ? 0 : Number(name.slice(0, 2)),
      title: intro ? 'Start here' : heading.replace(/^\d+\.\s*/, ''),
      lessons,
    }
  })
  .sort((a, b) => a.number - b.number)

fs.writeFileSync(out, JSON.stringify(chapters, null, 1) + '\n')
// What the landing page shows of the book: the list of lessons and the first exercise, without the book itself.
const outline = {
  chapters: chapters.map(({ slug, number, title, lessons }) => ({
    slug, number, title,
    exercises: lessons.reduce((n, l) => n + l.exercises.length, 0),
    lessons: lessons.map((l) => ({ slug: l.slug, title: l.title })),
  })),
  first: chapters.flatMap((c) => c.lessons.flatMap((l) => l.exercises))[0],
}
fs.writeFileSync(path.join(web, 'src', 'book', 'outline.json'), JSON.stringify(outline, null, 1) + '\n')
console.log(`gen-book: ${chapters.length} chapters, ${chapters.flatMap((c) => c.lessons).length} lessons, ${chapters.flatMap((c) => c.lessons.flatMap((l) => l.exercises)).length} exercises`)
