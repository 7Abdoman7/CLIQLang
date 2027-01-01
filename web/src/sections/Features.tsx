import { useRef, type ReactNode } from 'react'
import { AudioWaveform, Boxes, Cable, Cpu, GraduationCap, Network, PlugZap, ShieldCheck, SquareTerminal, Waves, Waypoints, Eraser } from 'lucide-react'
import { gsap } from 'gsap'
import { ScrollTrigger } from 'gsap/ScrollTrigger'
import { useGSAP } from '@gsap/react'
import { Chip, Section } from '@/components/Section'
import { BackendArt, CasesArt, ChaptersArt, FormatsArt, StepArt, VqeArt } from '@/components/PhoneArt'
import { Terminal, P, C, Q } from '@/components/Terminal'
import facts from '@/data/facts.json'
import { LINKS } from '@/lib/links'

gsap.registerPlugin(ScrollTrigger, useGSAP)

const gates = ['H', 'X', 'Y', 'Z', 'S', 'T', 'SX', 'CX', 'CCX', 'SWAP', 'ISWAP', 'RZZ', 'Rx', 'Ry', 'Rz', 'U3', 'CSWAP', 'MATRIX']

function Tile({ icon, title, children, className = '', foot, art }: { icon: ReactNode; title: string; children: ReactNode; className?: string; foot?: ReactNode; art?: ReactNode }) {
  return (
    <article data-tilt className={`group panel relative flex flex-col gap-3 overflow-hidden p-6 ${className}`}>
      <div className="flex items-center gap-3 text-brand-hi">{icon}<h3 className="text-lg font-semibold tracking-tight text-ink">{title}</h3></div>
      <div className="text-ink-muted">{children}</div>
      {art}
      {foot && <div className="mt-auto pt-2">{foot}</div>}
    </article>
  )
}

export function Features() {
  const root = useRef<HTMLDivElement>(null)
  const marquee = useRef<HTMLDivElement>(null)
  useGSAP(() => {
    const mm = gsap.matchMedia()
    mm.add('(prefers-reduced-motion: no-preference)', () => {
      // the gate tape runs on its own, and faster when you scroll faster
      const tape = gsap.to(marquee.current, { xPercent: -50, duration: 40, ease: 'none', repeat: -1 })
      const settle = gsap.to(tape, { timeScale: 1, duration: 1.2, ease: 'power2.out', paused: true })
      ScrollTrigger.create({
        trigger: root.current, start: 'top bottom', end: 'bottom top',
        onUpdate: (s) => {
          tape.timeScale(1 + Math.min(9, Math.abs(s.getVelocity()) / 260))
          settle.invalidate().restart()
        },
      })
    })
  }, { scope: root })

  return (
    <div ref={root}>
      <Section id="why" eyebrow="But wait, there is more" title="A whole quantum toolkit. In one binary." sub="Side effects include entanglement. Not valid with classical computers (they still work, we checked).">
        <div data-stagger data-stack className="flex flex-col gap-4 md:grid md:grid-cols-6">
          <Tile className="md:col-span-4" icon={<SquareTerminal size={20} aria-hidden />} title="A language you can read">
            <p className="mb-4">Gates, controls, macros, loops, measurement with classical control, oracles, noise and custom <code className="font-mono text-cyan">MATRIX</code> gates. A circuit is a text file.</p>
            <Terminal title="ghz.cliq">
<C># a three-qubit GHZ state</C>{`
H [0]
X [0] [1]
X [0] [2]
`}<Q>{`MEASURE [0,1,2]`}</Q>
            </Terminal>
          </Tile>
          <Tile className="md:col-span-2" icon={<Waypoints size={20} aria-hidden />} title="Step through it" art={<StepArt />}>
            <p>The <code className="font-mono text-cyan">cliq&gt;</code> prompt has <code className="font-mono text-cyan">forward</code>, <code className="font-mono text-cyan">backward</code> and <code className="font-mono text-cyan">draw</code>. Like a debugger, but the bug is physics.</p>
          </Tile>
          <Tile className="md:col-span-2" icon={<Cpu size={20} aria-hidden />} title="Four backends" art={<BackendArt />}>
            <p>State vector, density matrix, stabilizer (Clifford circuits, thousands of qubits) and matrix product state. Bring a bigger circuit. We will find a backend.</p>
          </Tile>
          <Tile className="md:col-span-2" icon={<Boxes size={20} aria-hidden />} title="VQE mode" art={<VqeArt />}>
            <p>Mark an angle with <code className="font-mono text-cyan">@</code> and CLIQ tunes it: <code className="font-mono">bfgs</code>, <code className="font-mono">lbfgs</code>, <code className="font-mono">cobyla</code>, <code className="font-mono">spsa</code>, plus built-in UCCSD and QAOA ansatz.</p>
          </Tile>
          <Tile className="md:col-span-2" icon={<Network size={20} aria-hidden />} title="Plays well with others" art={<FormatsArt />}>
            <p>OpenQASM 2 and 3 in and out, <code className="font-mono text-cyan">--json</code>, Qiskit's gate matrices. Diff your answers against Qiskit like a responsible adult.</p>
          </Tile>
          <Tile className="md:col-span-6" icon={<AudioWaveform size={20} aria-hidden />} title="Noise from real chips" foot={<Chip tone="cyan">The numbers are a dated snapshot, not today's machine.</Chip>}>
            <p className="mb-4"><code className="font-mono text-cyan">NOISE FROM ibm_fez</code> puts your circuit on a real IBM chip and applies its gate errors, <code className="font-mono">T1</code>, <code className="font-mono">T2</code> and readout errors, with no account. <code className="font-mono text-cyan">cliq noise</code> shows ideal against noisy and what hurts most.</p>
            <Terminal title="cliq noise bell-fez.cliq">{`result   ideal    noisy
00      0.5000   0.4921
11      0.5000   0.4776
01      0.0000   0.0155
10      0.0000   0.0147

Hellinger fidelity  0.9697`}</Terminal>
          </Tile>
          <Tile className="md:col-span-3" icon={<PlugZap size={20} aria-hidden />} title="Real hardware" foot={<Chip>Run live on IonQ's cloud simulator. IBM and Braket are tested against mock servers only, so far. We are being honest. It is a feature.</Chip>}>
            <p>IBM Quantum, IonQ and Amazon Braket through <code className="font-mono">curl</code>. Nothing is submitted without a confirmation question. Before that, give your circuit a chip shape and <code className="font-mono text-cyan">cliq map</code> shows the SWAPs your qubit placement costs.</p>
          </Tile>
          <Tile className="md:col-span-6" icon={<Cable size={20} aria-hidden />} title="Big chips, other tools" foot={<Chip tone="cyan">Wiring only: error rates in those files are not read. Mapping needs no state, so no 24-qubit limit there.</Chip>}>
            <p className="mb-4">Map circuits of up to 1024 qubits. Read chip files from Qiskit, pytket and Amazon Braket with <code className="font-mono text-cyan">CHIP file</code> or <code className="font-mono text-cyan">--chip</code>, trade layouts with <code className="font-mono text-cyan">--map</code> and <code className="font-mono text-cyan">--save-layout</code>, and check what another tool routed.</p>
            <Terminal title="cliq map">
<P>cliq map routed.qasm --routed --chip "line 3"</P>{`
Chip: line 3 (3 qubits)
Qubits used: 3
Gates on 2+ qubits: 2   SWAP gates: 0   Depth: 3
1 gate on qubits that are not joined:
  line 5: cx on 0, 2
`}
            </Terminal>
          </Tile>
          <Tile className="md:col-span-3" icon={<SquareTerminal size={20} aria-hidden />} title="Python and Jupyter" foot={<Chip tone="cyan">Runs CLIQ, OpenQASM, Qiskit and Cirq circuits on the same simulator. It does not include the cliq command.</Chip>}>
            <Terminal title="python">
<P>pip install cliq-lang</P>{`
>>> import cliq
>>> cliq.run("H [0]\\nX [0] [1]\\n", shots=1000, seed=7)
`}<Q>{`{'00': 498, '11': 502}`}</Q>
            </Terminal>
          </Tile>
          <Tile className="md:col-span-3" icon={<GraduationCap size={20} aria-hidden />} title="Learn by doing" art={<ChaptersArt count={facts.chapters} />}>
            <p>A <a className="text-ink underline decoration-hairline-strong underline-offset-4 hover:decoration-cyan" href={LINKS.book}>guide book</a> from one qubit to VQE: {facts.chapters} chapters and {facts.exercises} exercises that <code className="font-mono text-cyan">cliq check</code> grades.</p>
          </Tile>
          <Tile className="md:col-span-3" icon={<ShieldCheck size={20} aria-hidden />} title="Trustworthy" art={<CasesArt />}>
            <p>{facts.cases.toLocaleString('en-US')} recorded end-to-end cases pin the behaviour and are replayed in CI. A <a className="text-ink underline decoration-hairline-strong underline-offset-4 hover:decoration-cyan" href={LINKS.doi}>DOI on Zenodo</a> and a <code className="font-mono">CITATION.cff</code> make it citable.</p>
          </Tile>
        </div>
        {/* outside the pile: on a phone its height would become the height of every card */}
        <div data-stagger className="mt-4">
          <Tile className="mb-4" icon={<Eraser size={20} aria-hidden />} title="Take the noise back out" foot={<Chip tone="cyan">Up to 13 qubits. Corrected values come with a larger error bar: that is the price.</Chip>}>
            <p className="mb-4"><code className="whitespace-nowrap font-mono text-cyan">--mitigate readout,zne</code> inverts readout errors and extrapolates to zero noise by running every gate 1, 3 and 5 times over.</p>
            <Terminal title="cliq bell.cliq --expect &quot;Z0 Z1&quot; --mitigate readout,zne --seed 1">{`ideal        1.000000
raw          0.740234 +- 0.010505
mitigated    0.971486 +- 0.030297`}</Terminal>
          </Tile>
          <Tile icon={<Waves size={20} aria-hidden />} title="Noise, down to the qubit" foot={<Chip tone="cyan">The playground has no files. There, write the rates into the circuit.</Chip>}>
            <p className="mb-4">Real machines are unfair: one gate is worse, one qubit reads badly. Say which, with <code className="whitespace-nowrap font-mono text-cyan">NOISE DEP CNOT = 0.02</code> or <code className="whitespace-nowrap font-mono text-cyan">NOISE DEP [0] = 0.01</code>. Group rates in a <code className="whitespace-nowrap font-mono text-cyan">{'NOISE { }'}</code> block, or keep them in a file that many circuits share, named in the circuit or with <code className="whitespace-nowrap font-mono text-cyan">--noise FILE</code>.</p>
            <p className="mb-4">Noise over time too: <code className="whitespace-nowrap font-mono text-cyan">NOISE T1 = 100us</code> and <code className="whitespace-nowrap font-mono text-cyan">T2</code> relax qubits while gates run, <code className="whitespace-nowrap font-mono text-cyan">NOISE IDLE</code> hits the ones that wait, <code className="whitespace-nowrap font-mono text-cyan">DEP2</code> hits a pair together, reading 0 and 1 can fail at different rates, and <code className="whitespace-nowrap font-mono text-cyan">KRAUS</code> takes a channel you write yourself.</p>
            <p className="mb-4">Large circuits too: <code className="whitespace-nowrap font-mono text-cyan">--backend stabilizer</code> and <code className="whitespace-nowrap font-mono text-cyan">mps</code> run noisy histories on hundreds of qubits, and VQE shows the noisy energy beside the ideal one.</p>
            <div className="grid gap-3 md:grid-cols-2">
              <Terminal title="device.noise">
<C># a made-up device</C>{`
DEP = 0.001
NOISE {
  DEP CNOT = 0.02
  MEAS_ERROR [1] = 0.03
}`}
              </Terminal>
              <Terminal title="bell.cliq">
<Q>{`NOISE FROM "device.noise"`}</Q>{`
H [0]
X [0] [1]`}
              </Terminal>
            </div>
          </Tile>
        </div>
      </Section>
      <div className="overflow-hidden border-y border-hairline py-4" aria-hidden>
        <div ref={marquee} className="flex w-max font-mono text-sm text-ink-subtle">
          {[...gates, ...gates, ...gates, ...gates].map((g, i) => <span key={i} className="mr-3 rounded-md border border-hairline px-3 py-1">{g}</span>)}
        </div>
      </div>
    </div>
  )
}
