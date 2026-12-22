import { Section } from '@/components/Section'
import { LINKS } from '@/lib/links'

const faq: [string, string][] = [
  ['Do I need a quantum computer?', 'No. CLIQ simulates circuits on your own machine: up to 22 qubits in the browser playground and more in the native binary. A path to IBM Quantum, IonQ and Amazon Braket exists, but it is tested against mock servers and the IonQ simulator, not yet against every live service.'],
  ['Does it need Java?', 'No. CLIQ was ported to Rust. It is one native binary with no other runtime.'],
  ['Is it really open source?', 'Yes. MIT licensed.'],
  ['Can I cite it?', 'Yes. There is a DOI on Zenodo and a CITATION.cff in the repository.'],
  ['Does the Python package replace the command?', 'No. pip install cliq-lang runs CLIQ, OpenQASM, Qiskit and Cirq circuits from Python and Jupyter, but it does not include the cliq command or its interactive prompt. Install the binary for those.'],
  ['Why is it called CLIQ?', 'Command-line quantum. The click is the sound of a qubit being measured. That second part is a joke.'],
]

export function Faq() {
  return (
    <Section id="faq" eyebrow="FAQ" title="Questions people ask. Some of them even asked.">
      <div className="faq max-w-3xl divide-y divide-hairline border-y border-hairline">
        {faq.map(([q, a]) => (
          <details key={q} className="group py-4">
            <summary className="flex cursor-pointer list-none items-center justify-between gap-4 text-lg font-medium marker:content-none">
              {q}<span aria-hidden className="text-ink-subtle transition-transform group-open:rotate-45">+</span>
            </summary>
            <p className="mt-3 text-ink-muted">{a}</p>
          </details>
        ))}
      </div>
      <p className="mt-6 text-sm text-ink-subtle">Something else? <a className="text-ink underline underline-offset-4" href={LINKS.issues}>Open an issue. It is cheaper than a quantum consultant.</a></p>
    </Section>
  )
}
