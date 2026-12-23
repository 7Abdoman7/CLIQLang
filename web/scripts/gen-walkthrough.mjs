// Splits docs/WALKTHROUGH.md into its chapters (`##`) for the Walkthrough tab, and writes
// src/walkthrough/walkthrough.json. The JSON is committed, so web/ still builds on its own (Vercel);
// without ../docs it is kept as it is.
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const web = path.join(path.dirname(fileURLToPath(import.meta.url)), '..')
const source = path.join(web, '..', 'docs', 'WALKTHROUGH.md')
const out = path.join(web, 'src', 'walkthrough', 'walkthrough.json')

if (!fs.existsSync(source)) {
  console.log('gen-walkthrough: no ../docs/WALKTHROUGH.md, keeping the committed walkthrough.json')
  process.exit(0)
}

// the id GitHub gives a heading (as in src/lib/anchor.ts), so links into the file keep working
const anchorOf = (s) => s.toLowerCase().replace(/[^\p{L}\p{N}\s_-]/gu, '').trim().replace(/\s/g, '-')
const plain = (s) => s.replace(/`/g, '')

const chapters = []
let intro = []
let fenced = false
for (const line of fs.readFileSync(source, 'utf8').replace(/\r\n/g, '\n').split('\n')) {
  if (line.startsWith('```')) fenced = !fenced
  const heading = fenced ? null : line.match(/^(##|###) (.*)$/)
  const chapter = chapters.at(-1)
  if (heading?.[1] === '##') {
    const [, number, title] = heading[2].match(/^(\d+)\.\s+(.*)$/) ?? [null, '0', heading[2]]
    chapters.push({ slug: anchorOf(heading[2]), number: Number(number), title: plain(title), lines: [], sections: [] })
    continue
  }
  if (heading && chapter) chapter.sections.push({ slug: anchorOf(heading[2]), title: plain(heading[2]) })
  if (chapter) chapter.lines.push(line)
  else if (!/^#{1,3} /.test(line)) intro.push(line)
}

const tidy = (lines) => lines.join('\n').trim().replace(/\n+---$/, '').trim()
const data = {
  // without "you can also read this guide on the website": the reader is there
  intro: tidy(intro).replace(/\n+You can also read this guide (?:.+\n?)+/, '\n').trim(),
  // the table of contents is the list beside the page
  chapters: chapters.filter((c) => c.number).map(({ lines, ...c }) => ({ ...c, body: tidy(lines) })),
}
fs.writeFileSync(out, JSON.stringify(data, null, 1) + '\n')
console.log(`gen-walkthrough: ${data.chapters.length} chapters, ${data.chapters.flatMap((c) => c.sections).length} sections`)
