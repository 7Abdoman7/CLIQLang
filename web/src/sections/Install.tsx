import { useState } from 'react'
import { Download, Share2 } from 'lucide-react'
import { Section } from '@/components/Section'
import { CopyButton } from '@/components/CopyButton'
import { prefersReducedMotion } from '@/hooks/useReducedMotion'
import facts from '@/data/facts.json'
import { LINKS } from '@/lib/links'

const v = facts.version
type Tab = 'Linux' | 'macOS' | 'Windows' | 'cargo' | 'Python' | 'VS Code'
// `download`: the steps are for a person, so the tab offers the file instead of a Copy button
const tabs: Record<Tab, { cmd: string; note: string; download?: string }> = {
  Linux: { cmd: `curl -LO ${LINKS.releases}/download/v${v}/cliq-v${v}-x86_64-linux.tar.gz\ntar xzf cliq-v${v}-x86_64-linux.tar.gz\nmkdir -p ~/.local/bin\ninstall -m 755 cliq-*/cliq ~/.local/bin/cliq\ncliq`, note: 'Make sure ~/.local/bin is on your PATH.' },
  macOS: { cmd: `curl -LO ${LINKS.releases}/download/v${v}/cliq-v${v}-aarch64-macos.tar.gz\ntar xzf cliq-v${v}-aarch64-macos.tar.gz\nmkdir -p ~/.local/bin\ninstall -m 755 cliq-*/cliq ~/.local/bin/cliq\nxattr -d com.apple.quarantine ~/.local/bin/cliq`, note: 'Apple Silicon shown. On Intel use the x86_64-macos archive. Make sure ~/.local/bin is on your PATH.' },
  Windows: { cmd: `1. Download cliq-v${v}-x86_64-windows.zip\n2. Unzip it\n3. Put cliq.exe in a folder on your PATH\n4. Open a terminal and type: cliq`, note: 'Archives for every platform are on the releases page.', download: `${LINKS.releases}/download/v${v}/cliq-v${v}-x86_64-windows.zip` },
  cargo: { cmd: `cargo install --git ${LINKS.repo} cliq`, note: 'Needs Rust 1.88 or newer.' },
  Python: { cmd: 'pip install cliq-lang', note: 'Runs circuits from Python and Jupyter. It does not include the cliq command.' },
  'VS Code': { cmd: 'code --install-extension 7Abdoman7.cliq-lang', note: 'Syntax highlighting, diagnostics and the language server.' },
}

const detect = (): Tab => {
  const ua = navigator.userAgent
  return /Windows/.test(ua) ? 'Windows' : /Mac/.test(ua) ? 'macOS' : 'Linux'
}

// CLIQ runs on computers, so a phone can hand the command over to one
const canSend = window.matchMedia('(pointer: coarse)').matches && !!navigator.share
const send = (text: string) => { navigator.share({ title: 'Install CLIQ', text, url: 'https://cliqlang.org/#install' }).catch(() => { /* changed their mind */ }) }

export function Install() {
  const [tab, setTab] = useState<Tab>(detect)
  const { download } = tabs[tab]
  const names = Object.keys(tabs) as Tab[]
  const onKey = (e: React.KeyboardEvent) => {
    const i = names.indexOf(tab)
    if (e.key === 'ArrowRight') setTab(names[(i + 1) % names.length])
    if (e.key === 'ArrowLeft') setTab(names[(i + names.length - 1) % names.length])
  }
  return (
    <Section id="install" eyebrow="Close the deal" title="Installation takes about as long as this sentence.">
      <div className="panel overflow-hidden">
        <div role="tablist" aria-label="Install method" onKeyDown={onKey} className="swipe flex gap-1 overflow-x-auto border-b border-hairline bg-surface-2 p-2">
          {names.map((n) => (
            <button key={n} role="tab" aria-selected={tab === n} tabIndex={tab === n ? 0 : -1} onClick={(e) => { setTab(n); e.currentTarget.scrollIntoView({ block: 'nearest', inline: 'center', behavior: prefersReducedMotion() ? 'auto' : 'smooth' }) }} className={`whitespace-nowrap rounded-md px-3.5 py-2 text-sm transition-colors ${tab === n ? 'bg-brand text-white' : 'text-ink-muted hover:text-ink'}`}>{n}</button>
          ))}
        </div>
        <div role="tabpanel" className="p-5">
          <div className="mb-3 flex items-center justify-between gap-3"><p className="text-sm text-ink-subtle">{tabs[tab].note}</p>{download
            ? <a href={download} className="btn-shine inline-flex min-h-8 shrink-0 items-center gap-1.5 rounded-md bg-brand px-3 py-1.5 text-sm font-medium text-white"><Download size={14} aria-hidden /> Download .zip</a>
            : <CopyButton text={tabs[tab].cmd} />}</div>
          <pre className="m-0 overflow-x-auto rounded-lg bg-canvas p-4 font-mono text-sm text-ink">{tabs[tab].cmd}</pre>
          {canSend && (
            <button type="button" onClick={() => send(download ? `${tabs[tab].cmd}\n${download}` : tabs[tab].cmd)} className="btn-shine mt-4 inline-flex h-12 w-full items-center justify-center gap-2 rounded-lg bg-brand font-medium text-white">
              <Share2 size={16} aria-hidden /> Send it to your computer
            </button>
          )}
        </div>
      </div>
      <p className="mt-4 font-mono text-xs text-ink-subtle">Terms and conditions: the Born rule. Cancellation policy: you cannot unmeasure a qubit.</p>
    </Section>
  )
}
