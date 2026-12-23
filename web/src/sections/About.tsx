import { useRef, useState, type KeyboardEvent, type PointerEvent } from 'react'
import { ArrowUpRight, MapPin } from 'lucide-react'
import { gsap } from 'gsap'
import { ScrollTrigger } from 'gsap/ScrollTrigger'
import { useGSAP } from '@gsap/react'
import { Chip, Section } from '@/components/Section'
import { prefersReducedMotion } from '@/hooks/useReducedMotion'
import photo from '@/assets/abdelrahman.webp'

gsap.registerPlugin(ScrollTrigger, useGSAP)

// Public profile only: no phone number, email or street address belongs here.
const profiles: [string, string][] = [
  ['GitHub', 'https://github.com/7Abdoman7'],
  ['LinkedIn', 'https://www.linkedin.com/in/abdelrahman-elsayed-4230b5261/'],
  ['ORCID', 'https://orcid.org/0009-0009-1618-2404'],
]

type Entry = { title: string; meta: string; text: string; href?: string }
type Tab = { id: string; label: string; note: string; entries: Entry[] }

const tabs: Tab[] = [
  {
    id: 'work', label: 'Work', note: 'Internship done, teaching done. Measured, collapsed, on the record.',
    entries: [
      { title: 'Quantum Software Engineer Intern, Brightskies', meta: 'Four months, from Jan 2026', text: 'Quantum software for optimization, simulation and data problems, built and benchmarked with Qiskit and hybrid workflows.', href: 'https://brightskiesinc.com/' },
      { title: 'Teaching Assistant, Alexandria University', meta: 'Sep 2025 to Jan 2026', text: 'Switching Theory and Computation, for more than 35 students.' },
    ],
  },
  {
    id: 'research', label: 'Research', note: 'Peer reviewed. By actual peers, not the fictional ones above.',
    entries: [
      { title: 'N-Qubit Teleportation Protocol with Generalized GHZ State', meta: 'NILES 2025, IEEE', text: 'Teleporting more than one qubit at a time. No cats were moved.', href: 'https://ieeexplore.ieee.org/document/11232250' },
      { title: "Quantum and classical algorithms for the 1D Burgers' equation", meta: 'arXiv 2026, accepted at ICMSI 2026', text: 'With co-authors: quantum tensor networks, HSE and PINNs, side by side.', href: 'https://arxiv.org/abs/2602.04239' },
      { title: 'Top 3 worldwide, WISER Womanium 2025', meta: 'Quantum tensor network PDE solver', text: 'A co-developed hybrid solver, benchmarked against classical fluid dynamics.' },
      { title: '2nd place, Air Quality Quantum Computing Competition', meta: 'Nile University', text: 'Forecasting air quality with a quantum LSTM.' },
    ],
  },
  {
    id: 'projects', label: 'Projects', note: 'One of these you are standing inside right now.',
    entries: [
      { title: 'CLIQ', meta: 'Quantum programming language', text: 'The thing this whole website will not stop talking about.', href: 'https://github.com/7Abdoman7/CLIQLang' },
      { title: 'Easy-VQE', meta: 'Python package', text: 'An open-source wrapper around Qiskit and PennyLane for chemistry and optimization problems.', href: 'https://github.com/7Abdoman7/easy_vqe' },
      { title: 'Javantum V2', meta: 'Graduation project', text: 'A Java quantum simulator with live Bloch spheres and a quantum neural network module.' },
    ],
  },
  {
    id: 'community', label: 'Community', note: 'Explains qubits for fun. Has been asked to stop at dinner.',
    entries: [
      { title: 'QML in Arabic', meta: '10+ episodes, 1,000+ views', text: 'A video series on quantum machine learning, in Arabic.', href: 'https://youtube.com/playlist?list=PLN1LeiVOhvGEijNsbDRQxIboKyn78aqBU' },
      { title: 'Director of Education, EGQCC', meta: 'Egypt Quantum Computing Community', text: 'Runs the learning tracks and leads the quantum machine learning one.', href: 'https://www.linkedin.com/company/egypt-quantum-computing-community' },
      { title: 'Instructor, iQafe', meta: 'Teaching', text: 'Machine learning, deep learning, quantum machine learning and quantum computing basics.', href: 'https://www.linkedin.com/company/iqafe/' },
      { title: 'Mentor', meta: 'Qiskit Advocate Mentorship Program and two hackathons', text: 'PAQC 2026 and the Alexandria Quantum Hackathon 2025.' },
    ],
  },
  {
    id: 'papers', label: 'Credentials', note: 'Framed, figuratively.',
    entries: [
      { title: 'MSc in Computer Science', meta: 'Alexandria University, Sep 2025 to now', text: 'In progress, like all good quantum states.' },
      { title: 'BEng, Computer and Communication Engineering', meta: 'Alexandria University, 2020 to 2025', text: 'Where the circuits were still classical.' },
      { title: 'IBM Certified Quantum Developer (Qiskit v2.X)', meta: 'Certification', text: 'Also a Qiskit Advocate, QAMP Mentor, Womanium Fellow and QGSS 2025 (Excellence).' },
    ],
  },
]

const skills = ['Qiskit', 'PennyLane', 'VQE', 'QAOA', 'QPE', 'QML', 'Error mitigation', 'Python', 'C++', 'Java', 'CUDA', 'OpenMP', 'PyTorch', 'TensorFlow', 'Linux', 'Docker']

// A joke distribution, not a measurement of anybody. The weights add up to 1.
const states: [string, number][] = [['Engineer', 0.4], ['Researcher', 0.3], ['Teacher', 0.2], ['Asleep', 0.1]]
const zero = states.map(() => 0)

function sample() {
  let r = Math.random()
  const i = states.findIndex(([, p]) => (r -= p) < 0)
  return i < 0 ? states.length - 1 : i
}

function Measure() {
  const [counts, setCounts] = useState(zero)
  const [last, setLast] = useState<number | null>(null)
  const shots = counts.reduce((a, b) => a + b, 0)
  const run = (n: number) => {
    const next = [...counts]
    let hit = 0
    for (let k = 0; k < n; k++) next[(hit = sample())]++
    setCounts(next)
    setLast(hit)
  }
  return (
    <div className="panel p-5">
      <p className="font-mono text-sm text-cyan">MEASURE [abdelrahman]</p>
      <p className="mt-1 text-sm text-ink-muted" aria-live="polite">
        {last === null ? 'Currently in superposition. Measure to find out.' : `Collapsed to: ${states[last][0]}. ${shots.toLocaleString('en-US')} shot${shots === 1 ? '' : 's'} so far.`}
      </p>
      <ul className="mt-4 space-y-2">
        {states.map(([name, p], i) => {
          const share = shots ? counts[i] / shots : p
          return (
            <li key={name} className="grid grid-cols-[5.5rem_1fr_3rem] items-center gap-3 font-mono text-xs">
              <span className={last === i ? 'text-ink' : 'text-ink-subtle'}>|{name}⟩</span>
              <span className="h-2 overflow-hidden rounded-full bg-surface-3" aria-hidden>
                <span className={`block h-full origin-left rounded-full transition-transform duration-500 ${shots ? 'bg-cyan' : 'bg-brand/50'}`} style={{ transform: `scaleX(${share})` }} />
              </span>
              <span className="tnum text-right text-ink-muted">{Math.round(share * 100)}%</span>
            </li>
          )
        })}
      </ul>
      <div className="mt-4 flex flex-wrap gap-2">
        <button type="button" onClick={() => run(1)} className="cursor-pointer rounded-md bg-brand px-3.5 py-1.5 text-sm font-medium text-white transition-colors hover:bg-brand-hi">Measure once</button>
        <button type="button" onClick={() => run(1000)} className="cursor-pointer rounded-md border border-hairline-strong px-3.5 py-1.5 text-sm text-ink-muted transition-colors hover:text-ink">1,000 shots</button>
      </div>
    </div>
  )
}

function Portrait() {
  const card = useRef<HTMLElement>(null)
  const tilt = (e: PointerEvent<HTMLElement>) => {
    if (e.pointerType !== 'mouse' || prefersReducedMotion()) return
    const r = e.currentTarget.getBoundingClientRect()
    const x = (e.clientX - r.left) / r.width - 0.5
    const y = (e.clientY - r.top) / r.height - 0.5
    gsap.to(card.current, { rotationY: x * 10, rotationX: -y * 10, transformPerspective: 900, duration: 0.4, ease: 'power2.out' })
  }
  const rest = () => { gsap.to(card.current, { rotationX: 0, rotationY: 0, duration: 0.6, ease: 'power3.out' }) }
  return (
    <figure ref={card} onPointerMove={tilt} onPointerLeave={rest} className="panel m-0 overflow-hidden p-2">
      <div className="overflow-hidden rounded-xl"><img data-photo src={photo} width={800} height={1000} loading="lazy" alt="Abdelrahman smiling with arms crossed on a sunny street lined with palm trees" className="block aspect-[4/5] w-full object-cover" /></div>
      <figcaption className="px-3 py-3">
        <p className="text-lg font-semibold tracking-tight">Abdelrahman Elsayed Ahmed</p>
        <p className="mt-1 flex items-center gap-1.5 text-sm text-ink-subtle"><MapPin size={14} aria-hidden /> Alexandria, Egypt</p>
      </figcaption>
    </figure>
  )
}

export function About() {
  const root = useRef<HTMLDivElement>(null)
  const [active, setActive] = useState(0)
  const tab = tabs[active]

  useGSAP(() => {
    const mm = gsap.matchMedia()
    mm.add('(prefers-reduced-motion: no-preference)', () => {
      gsap.from('[data-about]', {
        y: 40, opacity: 0, duration: 0.8, ease: 'power3.out', stagger: 0.1,
        scrollTrigger: { trigger: root.current, start: 'top 75%', once: true },
      })
    })
    // phones have no pointer to turn the portrait with, so it settles as you scroll
    mm.add('(max-width: 767px) and (prefers-reduced-motion: no-preference)', () => {
      gsap.fromTo('[data-photo]', { scale: 1.22, yPercent: -5 }, { scale: 1, yPercent: 0, ease: 'none', scrollTrigger: { trigger: '[data-photo]', start: 'top bottom', end: 'top 15%', scrub: true } })
    })
  }, { scope: root })

  const onKey = (e: KeyboardEvent) => {
    const step = e.key === 'ArrowRight' ? 1 : e.key === 'ArrowLeft' ? -1 : 0
    if (!step) return
    e.preventDefault()
    const next = (active + step + tabs.length) % tabs.length
    setActive(next)
    document.getElementById(`about-tab-${tabs[next].id}`)?.focus()
  }

  return (
    <div ref={root}>
      <Section id="about" eyebrow="About me" title="Those testimonials were fiction. I am not." sub="I am a quantum software engineer and IBM Certified Qiskit Developer. I work on quantum algorithms, research quantum machine learning and error mitigation, and built CLIQ so that trying a circuit takes less time than installing the tools.">
        <div className="grid gap-6 lg:grid-cols-[minmax(0,340px)_minmax(0,1fr)]">
          <div data-about className="mx-auto flex w-full max-w-sm flex-col gap-4 lg:max-w-none">
            <Portrait />
            <ul className="flex flex-wrap gap-2">
              {profiles.map(([name, href]) => (
                <li key={name}>
                  <a href={href} rel="me" className="inline-flex items-center gap-1 rounded-md border border-hairline-strong px-3 py-1.5 text-sm text-ink-muted transition-colors hover:text-ink">{name}<ArrowUpRight size={14} aria-hidden /></a>
                </li>
              ))}
            </ul>
          </div>

          <div className="flex min-w-0 flex-col gap-4">
            <div data-about><Measure /></div>
            <div data-about className="panel p-5">
              <div role="tablist" aria-label="About Abdelrahman" onKeyDown={onKey} className="flex flex-wrap gap-1">
                {tabs.map((t, i) => (
                  <button key={t.id} type="button" role="tab" id={`about-tab-${t.id}`} aria-selected={i === active} aria-controls="about-panel" tabIndex={i === active ? 0 : -1} onClick={() => setActive(i)}
                    className={`cursor-pointer rounded-full px-3.5 py-1.5 text-sm transition-colors ${i === active ? 'bg-surface-3 text-ink' : 'text-ink-subtle hover:text-ink'}`}>
                    {t.label}
                  </button>
                ))}
              </div>
              <div role="tabpanel" id="about-panel" aria-labelledby={`about-tab-${tab.id}`} tabIndex={0} className="mt-4">
                <p className="mb-4"><Chip tone="cyan">{tab.note}</Chip></p>
                <ul key={tab.id} className="animate-in fade-in slide-in-from-bottom-2 divide-y divide-hairline duration-500">
                  {tab.entries.map((x) => (
                    <li key={x.title} className="py-3">
                      <p className="font-medium">
                        {x.href ? <a href={x.href} className="underline decoration-hairline-strong underline-offset-4 hover:decoration-cyan">{x.title}</a> : x.title}
                      </p>
                      <p className="font-mono text-xs text-ink-subtle">{x.meta}</p>
                      <p className="mt-1 text-sm text-ink-muted">{x.text}</p>
                    </li>
                  ))}
                </ul>
              </div>
            </div>
          </div>
        </div>
        <ul data-about aria-label="Skills" className="mt-6 flex flex-wrap gap-2 font-mono text-xs text-ink-subtle">
          {skills.map((s) => <li key={s} className="rounded-md border border-hairline px-3 py-1 transition-colors hover:border-cyan/40 hover:text-ink">{s}</li>)}
        </ul>
      </Section>
    </div>
  )
}
