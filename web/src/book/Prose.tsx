import { isValidElement, useMemo, type ReactNode } from 'react'
import Markdown, { type Components } from 'react-markdown'
import remarkGfm from 'remark-gfm'
import { Circuit } from './Circuit'
import { Code } from './Code'
import { anchorOf } from '@/lib/anchor'
import { resolveLink } from './data'

const textOf = (node: ReactNode): string =>
  Array.isArray(node) ? node.map(textOf).join('')
    : isValidElement<{ children?: ReactNode }>(node) ? textOf(node.props.children)
    : typeof node === 'string' || typeof node === 'number' ? String(node) : ''

/** The Markdown of one lesson. Every complete .cliq block becomes an editable circuit. */
export function Prose({ id, body, resolve = resolveLink }: { id: string; body: string; resolve?: (link: string) => string }) {
  const components = useMemo<Components>(() => ({
    h2: ({ children }) => <h2 className="mt-10 mb-4 text-2xl font-semibold tracking-tight first:mt-0">{children}</h2>,
    h3: ({ children }) => <h3 id={anchorOf(textOf(children))} className="mt-8 mb-3 text-lg font-semibold">{children}</h3>,
    p: ({ children }) => <p className="my-4 text-ink-muted">{children}</p>,
    ul: ({ children }) => <ul className="my-4 list-disc space-y-1.5 pl-5 text-ink-muted marker:text-ink-subtle">{children}</ul>,
    ol: ({ children }) => <ol className="my-4 list-decimal space-y-1.5 pl-5 text-ink-muted marker:text-ink-subtle">{children}</ol>,
    strong: ({ children }) => <strong className="font-semibold text-ink">{children}</strong>,
    a: ({ href = '', children }) => <a href={resolve(href)} className="text-brand-hi underline-offset-4 hover:underline">{children}</a>,
    blockquote: ({ children }) => <blockquote className="my-5 rounded-r-lg border-l-2 border-cyan/60 bg-cyan/5 px-4 py-0.5">{children}</blockquote>,
    table: ({ children }) => <div className="panel my-5 overflow-x-auto"><table className="w-full text-left text-sm">{children}</table></div>,
    th: ({ children }) => <th className="border-b border-hairline px-4 py-2 font-medium">{children}</th>,
    td: ({ children }) => <td className="border-b border-hairline px-4 py-2 align-top text-ink-muted">{children}</td>,
    code: ({ children }) => <code className="rounded bg-surface-3 px-1.5 py-0.5 font-mono text-[0.875em] text-ink">{children}</code>,
    pre: ({ children, node }) => {
      if (!isValidElement<{ className?: string; children?: ReactNode }>(children)) return <pre>{children}</pre>
      const lang = children.props.className?.replace('language-', '') ?? 'text'
      const code = String(children.props.children ?? '')
      // VQE knobs (@) and the `...` of a fragment only run in the command line, or not at all
      if (lang !== 'cliq' || /@|\.\.\./.test(code.replace(/#.*$/gm, ''))) return <Code code={code} lang={lang} />
      const n = node?.position?.start.line ?? 0
      return <Circuit id={`${id}:${n}`} code={code} label="circuit: edit it, then Run" />
    },
  }), [id, resolve])
  return <Markdown remarkPlugins={[remarkGfm]} components={components}>{body}</Markdown>
}
