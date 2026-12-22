import { CopyButton } from '@/components/CopyButton'

/** Read-only blocks: terminal sessions, and .cliq snippets that are not meant to run. */
function Line({ text, lang }: { text: string; lang: string }) {
  if (lang === 'cliq') {
    const hash = text.indexOf('#')
    if (hash < 0) return <>{text}</>
    return <>{text.slice(0, hash)}<span className="text-ink-subtle">{text.slice(hash)}</span></>
  }
  const prompt = text.match(/^(\$ |cliq> )/)?.[0]
  if (prompt) return <><span className="text-ink-subtle">{prompt}</span><span className="text-ink">{text.slice(prompt.length)}</span></>
  return <span className={text.startsWith('✓') ? 'text-ok' : text.startsWith('✗') ? 'text-bad' : ''}>{text}</span>
}

export function Code({ code, lang, label }: { code: string; lang: string; label?: string }) {
  const text = code.replace(/\n$/, '')
  return (
    <figure className="my-5 overflow-hidden rounded-xl border border-hairline bg-surface-1">
      <figcaption className="flex items-center justify-between border-b border-hairline px-3 py-1.5 font-mono text-xs text-ink-subtle">
        <span>{label ?? (lang === 'cliq' ? 'circuit' : 'terminal')}</span>
        <CopyButton text={text} />
      </figcaption>
      <pre data-lenis-prevent-touch className="m-0 overflow-x-auto p-4 font-mono text-sm leading-relaxed text-ink-muted">
        {text.split('\n').map((l, i) => <div key={i} className="min-h-[1lh]"><Line text={l} lang={lang} /></div>)}
      </pre>
    </figure>
  )
}
