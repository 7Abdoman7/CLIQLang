import { ExternalLink } from 'lucide-react'
import { Section } from '@/components/Section'
import { LINKS } from '@/lib/links'

export function Playground() {
  return (
    <Section id="playground" eyebrow="Playground" title="Try it. We dare you to break it."
      sub="The real simulator, compiled to WebAssembly, running in your browser. Nothing to install.">
      <div className="panel grid gap-6 p-6 sm:p-10 md:grid-cols-[1.4fr_1fr] md:items-center">
        <div>
          <p className="text-lg text-ink-muted">Write a circuit, or drag gates onto wires if typing is not your thing. Or paste OpenQASM, straight out of Qiskit, and watch us not complain. See the state vector, sample shots, export OpenQASM.</p>
          <p className="mt-3 text-sm text-ink-subtle">Limits, honestly: 22 qubits, 100,000 shots, and no VQE <code className="font-mono">@</code> knobs. Those live in the command line.</p>
          <a href={LINKS.playground} data-magnetic className="btn-shine mt-6 inline-flex items-center gap-2 rounded-lg bg-brand px-5 py-3 font-medium text-white transition-colors hover:bg-brand-hi">
            Open the playground <ExternalLink size={16} aria-hidden />
          </a>
        </div>
        <pre className="m-0 overflow-x-auto rounded-xl border border-hairline bg-canvas p-4 font-mono text-sm text-ink-muted"><span className="text-ink-subtle"># zero qubits is the most scalable circuit{'\n'}</span>H [0]{'\n'}X [0] [1]{'\n'}<span className="text-cyan">MEASURE [0,1]</span></pre>
      </div>
    </Section>
  )
}
