import { Pause, Play } from 'lucide-react'
import { PixelQ } from '@/components/Logo'
import facts from '@/data/facts.json'
import { setCalm, systemReduced, useCalm } from '@/lib/motion'
import { LINKS } from '@/lib/links'

const links: [string, string][] = [
  ['GitHub', LINKS.repo], ['Releases', LINKS.releases], ['PyPI', LINKS.pypi], ['VS Code', LINKS.vscode],
  ['Guide book', LINKS.book], ['Walkthrough', LINKS.walkthrough], ['Changelog', LINKS.changelog], ['DOI', LINKS.doi], ['Buy me a coffee', LINKS.support],
]

export function Footer() {
  const calm = useCalm()
  return (
    <footer className="border-t border-hairline px-4 py-12 sm:px-6">
      <div className="mx-auto flex max-w-[1200px] flex-col gap-8 md:flex-row md:justify-between">
        <div className="max-w-sm">
          <div className="flex items-center gap-2.5 font-semibold"><PixelQ className="size-6" title="CLIQ" />CLIQ <span className="font-mono text-xs font-normal text-ink-subtle">v{facts.version}</span></div>
          <p className="mt-3 text-sm text-ink-subtle">Superposition is free. Everything else is also free (MIT).</p>
          <p className="mt-2 text-sm text-ink-subtle">Built with Rust, React and an unreasonable number of semicolons.</p>
        </div>
        <nav aria-label="Footer"><ul className="grid grid-cols-2 gap-x-10 gap-y-2 text-sm sm:grid-cols-4 md:grid-cols-2">
          {links.map(([l, h]) => <li key={l}><a className="text-ink-muted hover:text-ink" href={h}>{l}</a></li>)}
        </ul></nav>
      </div>
      <div className="mx-auto mt-8 flex max-w-[1200px] flex-wrap items-center justify-between gap-3 font-mono text-xs text-ink-subtle">
        <p>Terms and conditions: the Born rule. No qubits were harmed.</p>
        {!systemReduced() && (
          <button type="button" onClick={() => setCalm(!calm)} className="inline-flex items-center gap-1.5 rounded-md border border-hairline-strong px-2.5 py-1.5 transition-colors hover:text-ink">
            {calm ? <Play size={12} aria-hidden /> : <Pause size={12} aria-hidden />}
            {calm ? 'Resume motion' : 'Pause motion'}
          </button>
        )}
      </div>
    </footer>
  )
}
