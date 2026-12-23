# CLIQLang marketing site: plan

Status: plan only. No site code is written by this document.
Target: a dark, fast, funny, scroll-driven site that sells CLIQ like a very confident salesman who is also
a very honest engineer. Working title for the pitch: **"CLIQ. Quantum circuits in your terminal."**
(the README's own slogan; the site keeps it as the H1 subtitle).

---

## 0. Ground truth: what exists today

Read before planning, so the plan builds on what is really there.

| Thing | Where | State |
|---|---|---|
| Site scaffold | `web/` | Vite 8, React 19, TypeScript, Tailwind 4 (`@tailwindcss/vite`), `gsap` + `@gsap/react`, `lenis`, `shadcn` (style `base-nova`, `@base-ui/react`), `lucide-react`, Geist Variable font, oxlint. `web/src/App.tsx` is a 3-card placeholder. |
| Lenis + GSAP wiring | `web/src/lib/smoothScroll.ts` | Correct pattern already: `autoRaf:false`, Lenis driven by `gsap.ticker`, `lenis.on('scroll', ScrollTrigger.update)`, `lagSmoothing(0)`. Reuse as is. |
| React Bits | `web/src/components/SplitText.tsx` | Only one component copied in so far (a GSAP `SplitText` variant with `rise/fade/blur/flip/pop/skew/wave`, hover lift, reduced-motion bypass). The rest are not installed yet. |
| shadcn | `web/src/components/ui/button.tsx` | Only `button`. `index.css` is still the stock light/dark shadcn neutral theme and must be re-themed. |
| Reference design | `web/DESIGN.md` | Already the Linear entry from awesome-design-md (see section 3). |
| Logo | `assets/logo/` (there is no `logo/final`) | `cliq-mark-{dark,light}.svg`, `cliq-icon-*`, `cliq-wordmark-*`, `cliq-lockup-*`, `favicon.svg/.ico`, `social-preview.svg/.png`, PNGs in `assets/logo/png/`. The mark is a pixel-art Q built from 15 stacked squares in `#7DD3FC` (shadow layers) and `#3B82F6` (front layer), the lockup/icon use `#2563EB`/`#7DD3FC`. `scripts/make_logo.py` regenerates them. |
| Old site | `website/` (`website/website/index.html`, `styles.css`, `scripts.js`) | A hand-written static site that `website/index.html` redirects to. It has its own copy of the logo, a developer bio and a contact form. The new site replaces it (section 12). |
| Playground | `editors/playground/` | Real simulator compiled to WebAssembly: `web/cliq.wasm` is 436,454 bytes (about 430 KB), plain C-ABI wrapper (`cliq.js` is 2 KB), `examples.json`, editor + diagnostics + state vector + shots + OpenQASM export. Limits: 22 qubits, 100,000 shots, no `@` VQE knobs. `build.sh` produces the wasm (needs `rustup target add wasm32-unknown-unknown`). CI builds it already (`.github/workflows/ci.yml`, job `playground`). |
| Benchmarks | `benchmarks/RESULTS.md`, `benchmarks/results/{results.json,plots/}` | Real, dated 2026-12-11/12, CLIQ vs Qiskit Aer, Cirq, qsim, Qulacs; every CLIQ row agrees with Aer. |
| Guide book | `book/` | 11 chapters (qubits, superposition, phase, measurement, entanglement, teleportation, oracles, Grover, QFT, noise, VQE), exercises graded by `cliq check` (33 of them). |
| Version | `my-maven-project/rust/app/Cargo.toml` | 2.3.0 (CHANGELOG dated 2026-12-12). |

The graphify graph (`graphify-out/`) was queried for the playground and its structure; product facts below come
from `README.md`, `CHANGELOG.md`, `benchmarks/RESULTS.md` and `editors/playground/README.md`. The build phase
must re-pull numbers from those files, not from this plan, so they stay true after the next release.

### Honesty rules (the site is a joke, the numbers are not)

1. Every number on the site is generated at build time from a checked-in JSON or markdown source (section 8, "data"), never typed by hand.
2. Benchmarks show the full picture, including where CLIQ loses: in `RESULTS.md`, **qsim is still faster at pure simulation on `random`, from 20 qubits** ("sim" column). The headline claim is the one the data supports: counting the whole process, CLIQ is fastest on every row shown; single thread, one pinned CPU, median of 3.
3. Real hardware is described as what it is: **tested against mock servers with real `curl`, not yet run against the live services**. The joke writes itself and we use it (section 6, "Hardware").
4. The Python package runs the state-vector simulator only; density, stabilizer, MPS and VQE are CLI-only. The site says so in the Python card.
5. No fake logos, fake customers or fake quotes from real people. The "testimonials" are obviously fictional characters (section 5, "Testimonials").
6. Brand reminder from the design-md skill: take layout/type/spacing ideas from the reference, keep CLIQ's own identity (blue logo palette), and do not reuse Linear's name or marks.

---

## 1. Concept and voice

### Big idea

**The site is a terminal that learned to sell.** Every section is a "sales call" with a very confident rep
(call them *Quentin*, an in-joke: Q, quantum, quantity) who is also the product's honest changelog. The
page scrolls like a demo: a circuit builds itself as you scroll, the state vector collapses when you click,
the benchmark bars race, and the call to action is a literal `cliq` prompt.

Tagline stack (use these three, in order, hero down to footer):

1. **Quantum circuits in your terminal.** (README, factual)
2. **One binary. Zero runtimes. A suspicious amount of qubits.** (hero kicker)
3. **Superposition is free. Everything else is also free (MIT).** (footer)

### Tone of voice

- **Confident salesman**: second person, short sentences, rhetorical questions, mock-urgent
  ("Operators are standing by. They are also qubits, so they are in several states at once.").
- **Technically honest**: every joke sits next to a real claim with a link or a number. The punchline never changes the fact.
- **Self-aware**: jokes at the expense of quantum hype, not of users or of competitors. Competitors are named only in benchmark tables, politely and with their real numbers.
- **Never**: invented pricing, fake urgency timers that actually block anything, dark-pattern cookie banners, jokes about Java users (the Java retirement is a feature, not a taunt; it gets one line in the changelog strip).

Sales-voice glossary (reusable bits):
"Act now" (it is MIT licensed, there is no later), "but wait, there is more" (before each feature row),
"results may vary" (next to every probability), "no qubits were harmed", "side effects include
entanglement", "terms and conditions: the Born rule".

### Voice dials by section

| Section | Funny | Technical | Note |
|---|---|---|---|
| Hero | 7 | 3 | Hook, logo, one real CLI line. |
| Live demo | 4 | 7 | The product speaks for itself. |
| Features | 6 | 6 | Salesman patter, real nouns. |
| Benchmarks | 3 | 9 | Almost straight; jokes only in captions. |
| Playground | 5 | 7 | Prompts the user to break it. |
| Install | 4 | 8 | Copy-pasteable commands first. |
| Testimonials | 10 | 1 | The one place it is pure comedy, clearly labelled fiction. |
| Final CTA | 8 | 4 | Close the deal. |

---

## 2. Site map

Single page (`/`) with eight anchored acts, plus a small number of real routes. Single-page keeps the pinned
scroll sequences as one continuous story; routes only exist where content is document-like.

```
/                     the show (sections below)
/playground           full-screen playground (same component as section 5, expanded; deep-linkable via ?code=<base64url>)
/benchmarks           full tables + plots, honest edition (same data source as section 4)
/404                  "This page is in an unobserved state." Offers a link home.
```

External links (not re-hosted): GitHub repo, releases, PyPI `cliq-lang`, VS Code Marketplace
`7Abdoman7.cliq-lang`, the guide book (`book/README.md` on GitHub), docs walkthrough, CHANGELOG, Zenodo DOI
`10.5281/zenodo.25117347`, paper draft.

Routing: `react-router` is not required for three pages; plan uses file-based simple hash routes or a tiny
router (decide in Phase 0; GitHub Pages needs a `404.html` SPA fallback either way, section 12).

Top nav (sticky, glass blur, hides on scroll down and returns on scroll up): logo mark, `Demo`, `Why CLIQ`,
`Speed`, `Playground`, `Install`, GitHub star button (static link, no API call), and a primary `Install` CTA.
A thin scroll-progress line under it (GSAP `scaleX` scrubbed to page progress).

---

## 3. Design system

### Reference

**Primary reference: the Linear entry from [awesome-design-md](https://github.com/VoltAgent/awesome-design-md)
(VoltAgent, MIT)**, already copied into `web/DESIGN.md` (frontmatter name `Linear-design-analysis`). Why it fits:
near-black canvas (`#010102`), hairline-bordered charcoal panels, one chromatic accent used with discipline,
tight negative-tracked display type, product UI framed in dark panels rather than atmospheric gradients.
That is exactly a developer-tool feel and it leaves the room we need for motion.

Runner-ups considered from the same collection: **Vercel** (more monochrome, less room for a brand colour) and
**Raycast** (more playful, but heavy gradients compete with scroll animation). Pick stays Linear. Phase 0
re-fetches the entry from the repo listing (the skill says to look up the exact folder name first, so no
guessing here) to confirm `web/DESIGN.md` is current and to read its "agent prompt guide" section as the
styling brief.

**What we take** from it: surface ladder, hairline borders, type scale and tracking, 8-px rhythm, 12/16 px
radii, button and input shapes, pill tabs, CTA banner structure, 96-px section rhythm.
**What we change**: swap the lavender `#5e6ad2` for CLIQ blue (below), no Linear fonts or marks, and add
a second, rare "quantum cyan" accent for live data. Everything else is ours.

### Colour tokens (Tailwind 4 `@theme`, replace the stock shadcn neutrals in `web/src/index.css`)

| Token | Value | Use |
|---|---|---|
| `canvas` | `#010102` | page background |
| `surface-1` / `-2` / `-3` | `#0f1011` / `#141516` / `#18191a` | cards, panels, popovers |
| `hairline` / `-strong` | `#23252a` / `#34343a` | borders |
| `ink` / `ink-muted` / `ink-subtle` | `#f7f8f8` / `#d0d6e0` / `#8a8f98` | text (check AA on each surface) |
| `brand` | `#2563EB` | primary buttons, focus ring, key lines (from the logo lockup) |
| `brand-hi` | `#3B82F6` | hover, front layer of the pixel Q |
| `cyan` | `#7DD3FC` | live data: amplitudes, probabilities, the circuit "current" glow, shadow layers of the pixel Q |
| `warn` | `#F5B544` | the honest-footnote chips ("results may vary") |
| `ok` / `bad` | `#27a644` / `#e5484d` | benchmark deltas, checker ✓ / ✗ |

Rule: blue is for action, cyan is for live state, amber is for footnotes. Nothing else gets colour.
One glow per viewport, maximum (a soft radial of `brand` at 12 percent, never a rainbow).

### Typography

- Display and text: **Geist Variable** (already installed via `@fontsource-variable/geist`), weights 500 to 700, tracking from the reference scale: display-xl 80/1.05/-3 px, display-lg 56/-1.8 px, display-md 40/-1 px, headline 28/-0.6 px.
- Mono: **Geist Mono** (add `@fontsource-variable/geist-mono`) for every code block, terminal and number that is data. Tabular numbers (`font-variant-numeric: tabular-nums`) on benchmark and probability digits.
- Fluid sizes with `clamp()`; display-xl is 44 px on 375-px phones.
- Body 16 px / 1.5, never smaller than 14 px.

### Layout and spacing

12-column grid, max width 1200 px, 24-px gutters (16 px on mobile), section padding 96 px desktop / 64 px
mobile, cards 12 px radius, hero panels 16 to 24 px. Hairline 1-px borders, never drop shadows on dark;
depth = surface step + border brightness + (rarely) a 1-px top inner highlight.

### Motion rules (the part that makes it feel expensive)

1. **One easing family**: `power3.out` for entrances, `power2.inOut` for scrubs, `expo.out` for hero. `back.out` only on easter eggs.
2. **Durations**: micro 0.18 s, UI 0.35 s, entrances 0.8 to 1.2 s, scrubbed sequences are length-agnostic.
3. **Scroll is the clock**: anything bigger than a hover is tied to ScrollTrigger (`scrub: 0.6` smoothing) or fires once (`once: true`). No looping decoration, except the cursor blink and the hero idle breathing at 0.15 amplitude.
4. **Transform and opacity only** for animation; `filter: blur()` only on text reveals under 10 px blur and never on large layers. No layout-property animation.
5. **Stagger budget**: at most 40 animated pieces in a viewport at once.
6. **Pin budget**: at most 4 pinned sections (hero, circuit builder, benchmark race, final CTA), each with a stated length in `vh`. Lenis keeps pins smooth; no `position:sticky` hacks mixed in the same section.
7. **Every animation has a static end state** that is also the reduced-motion state (section 9).

### Tokens as code

`web/src/index.css`: `@theme inline` block mapping the table above to `--color-*`, `--font-*`, `--radius-*`;
force `class="dark"` on `<html>` (the site is dark only; a light mode is an explicit non-goal for v1, noted
in section 13).

---

## 4. Component list

Own components (`web/src/components/`):

| Component | Purpose |
|---|---|
| `Nav`, `ScrollProgress` | sticky glass nav, progress line |
| `Section`, `SectionHeading` | wrappers with eyebrow, split-text heading, reveal hooks |
| `Terminal` | window chrome + typed output; props for lines, speed, prompt; used 4+ times (hero, install, easter eggs, 404) |
| `CircuitCanvas` | SVG/Canvas circuit drawn from a tiny gate list; supports "build step N" and "highlight current gate" (the signature visual) |
| `StateBars` | animated amplitude/probability bars with `|00⟩ … |11⟩` labels and tabular numbers |
| `BlochSphere` (optional, stretch) | light canvas Bloch sphere driven by the same state; if it threatens the budget, ship a 2-D version |
| `BenchRace` | animated horizontal bars from `results.json` (one workload at a time, toggle 1 thread / all cores) |
| `FeatureTile` | bento card with icon, title, one-liner, hover spotlight, optional mini-demo slot |
| `InstallTabs` | pill tabs (Binary, cargo, pip, VS Code) with copy button and OS auto-detect |
| `CopyButton` | copy + "Copied. Probably." toast |
| `PlaygroundEmbed` | wasm loader, editor, diagnostics, state/shots/QASM panels, share-by-URL |
| `QuoteCard` | testimonial-style fiction cards with a "FICTIONAL" tag |
| `Marquee` | gate-name ticker (H, X, Y, Z, S, T, SX, ISWAP, RZZ, U3 …) |
| `Footer` | links, DOI badge, license, the Born-rule joke |
| `Toast`, `Konami` | easter egg plumbing |

shadcn components to add (`npx shadcn@latest add …`; style `base-nova` is already configured):
`button` (exists), `tabs`, `tooltip`, `dialog`, `sonner` (toasts), `badge`, `card`, `accordion` (FAQ),
`command` (the Cmd+K palette), `scroll-area`, `switch` (reduced-motion / "boring mode" toggle), `separator`.
All are copied into the repo, so the dependency stays small.

React Bits components (copy-in, same as `SplitText` already is; **verify the shadcn registry name at install
time**, `web/components.json` currently has `"registries": {}` so a registry entry must be added or the
components pasted manually from reactbits.dev, TS + Tailwind variant):

| React Bits | Used for |
|---|---|
| `SplitText` (installed) | all headings, word/char reveals |
| `BlurText` or `ShinyText` | eyebrows and the hero kicker |
| `DecryptedText` or `ScrambledText` | the "quantum" word that scrambles then resolves (measurement joke) |
| `CountUp` | stats (qubits, cases, speed-ups) |
| `SpotlightCard` | feature tiles (cursor-following spotlight in `brand` at 10 percent) |
| `Magnet` / `MagnetLines` | CTA buttons and the hero background lines |
| `ScrollVelocity` or `ScrollReveal` | the gate marquee that speeds up with scroll speed |
| `StarBorder` / `BorderGlow` | the one primary CTA per viewport |
| `Aurora` or `Particles` (pick one, WebGL via `ogl`) | hero background only; disabled on low-power / reduced-motion / mobile (static SVG fallback) |
| `Stack` or `CardSwap` | the testimonial deck |
| `Dock` | mobile-friendly install shortcuts (stretch) |

Rule: React Bits components are *ingredients*. Each one is re-skinned with the tokens above, wrapped in the
reduced-motion guard (section 9), and measured against the budget (section 10) before it stays.

Hooks and libs (`web/src/hooks`, `web/src/lib`): `useReducedMotion`, `useInView`-free (ScrollTrigger handles it),
`useGsapScope`, `useLenis` (exposes `scrollTo` for nav links and `stop/start` for modals),
`usePlayground` (wasm lifecycle), `copyToClipboard`, `konami`, `data/` loaders (`bench.ts`, `facts.ts`).

---

## 5. Section storyboard (copy + effects)

Each act lists: **goal**, **what the visitor sees as they scroll**, **copy**, **effects** (GSAP / Lenis / React Bits).
Scroll lengths are in viewport heights (vh) of pinned scroll. Copy below is first-draft, to be tuned in Phase 4.

### Act 0. Loader (under 600 ms, skipped on repeat visits and reduced motion)

The pixel-Q mark assembles from its 15 squares (each square is one SVG `rect` from `cliq-mark-dark.svg`,
staggered from `random`, the "shadow" layer in cyan lands first, the blue front layer last). Then the page
fades in. This doubles as the logo moment. No spinner text, no fake "initializing quantum core".

### Act 1. Hero (pinned, 120vh of scroll)

- **Goal**: say what it is in 3 seconds, make them want to scroll, make them smile once.
- **Copy**
  - Eyebrow: `v2.3.0 · MIT · one binary`
  - H1: **Quantum circuits in your terminal.**
  - Sub: "Write a circuit in plain text. Step through it gate by gate. Watch the state change. No Java. No runtime. No excuses."
  - Kicker (small, mono, typed): `$ cliq bell.cliq` then `|00⟩ 0.7071   |11⟩ 0.7071   # results may vary (they will not, we seeded it)`
  - Buttons: **Install in 10 seconds** (primary) and `Try it in your browser` (secondary).
  - Salesman micro-line under buttons: "Free forever. Operators are standing by. They are also qubits, so they are in several states."
- **Effects**
  - H1 via `SplitText` (`effect="rise"`, `splitType="chars"`, `trigger="load"`), the word "terminal" gets `accentColor` (cyan flash settling to ink).
  - Background: `Aurora`/`Particles` very low intensity, or a CSS-only radial in `brand`; a sparse grid of 2-px dots that parallax at 0.1 to 0.3 with scroll (`gsap.to` with `scrub`).
  - The pixel-Q mark floats at 8 percent opacity behind the H1 and slowly separates its layers on scroll (shadow layers translate by `i * 6px` scrubbed), so the logo "unstacks" as you leave the hero. Real use of the logo's 15-square structure.
  - Terminal card (`Terminal`) types the Bell example; the two output lines resolve with `DecryptedText`.
  - Pin the hero for 120vh: the terminal translates up and scales to 0.92 while the next section's heading fades in under it (cross-fade, no jump cut).
  - Lenis smooth scroll global; `lenis.scrollTo` for nav links with `duration: 1.2`.

### Act 2. "Watch me build a quantum computer" (live circuit demo, pinned, 300vh)

The signature sequence. The circuit builds as you scroll; the state vector reacts; the user can also click.

- **Goal**: make a non-expert understand superposition and entanglement in under 20 seconds, with the real CLIQ output.
- **Scroll storyboard** (one pinned stage, 5 beats, scrubbed timeline):
  1. `0 to 15%` Two wires appear (`CircuitCanvas`), `|00⟩` bar at 100 percent. Caption: "Two qubits. They start boring. Like all of us before coffee."
  2. `15 to 40%` An `H [0]` gate slides onto wire 0 (stroke draw via `DrawSVGPlugin`-style dash-offset tween; all of GSAP's plugins are free as of 3.13, so `DrawSVGPlugin` is allowed, verify at install). Bars split: `|00⟩ 50%` and `|10⟩ 50%`. Caption: "Superposition. It is both. Do not ask it to pick. Yet."
  3. `40 to 65%` `X [0] [1]` (CNOT) drops in; a vertical control line draws, bars morph to `|00⟩ 50%` / `|11⟩ 50%`. Caption: "Entanglement. Two qubits, one opinion."
  4. `65 to 85%` Measurement gate appears; a "Measure!" button becomes active (the only non-scroll interaction). Click collapses to a random `00` or `11`, flashes cyan, and increments a counter ("00: 3, 11: 4"). Caption: "Results may vary. Statistically they will not."
  5. `85 to 100%` The whole thing zooms out into a terminal showing the **actual** CLIQ text of the circuit and the **actual** `cliq` output (generated by running the wasm at build or load time, so the numbers are real, not hand-typed).
- **Effects**: ScrollTrigger `pin: true`, `scrub: 0.6`, `anticipatePin`; GSAP timeline with labels per beat; `CircuitCanvas` and `StateBars` driven by a single `progress` value so reverse-scroll works for free; `CountUp` on the shot tallies; `Magnet` on the Measure button. On reduced motion the stage shows all 5 beats as a vertical sequence of static cards with the Measure button still working.
- **Honest footnote chip** (amber): "Simulated, on your CPU. Real quantum hardware has opinions of its own."

### Act 3. "But wait, there is more" (features, 90vh of pinned horizontal scroll, then a bento)

- **Goal**: show breadth, fast.
- **Part A: horizontal pinned rail (60vh scroll)**: five big panels slide sideways (ScrollTrigger `scrub`, `x` translate, `snap` to panel), each is a one-line promise with a mini terminal:
  1. **A language you can read.** `H [0]` `X [0] [1]` `MACRO BELL [a, b]:` ... "Gates, controls, macros, loops, measurement with classical control, oracles, noise, custom `MATRIX` gates."
  2. **Step through it.** `forward`, `backward`, `draw`: the `cliq>` prompt. "Like a debugger, but the bug is physics."
  3. **VQE mode.** `Ry(@) [0]` and `--vqe`: "Mark an angle with `@`. CLIQ tunes it. `bfgs`, `lbfgs`, `cobyla`, `spsa`, plus built-in UCCSD and QAOA ansatz."
  4. **Plays well with others.** OpenQASM 2.0/3.0 in and out, `--json`, Qiskit's gate matrices (global phase included). "Diff your answers against Qiskit like a responsible adult."
  5. **Four backends.** State vector, density matrix, stabilizer (Clifford circuits, thousands of qubits), matrix product state. "Bring a bigger circuit. We will find a backend."
- **Part B: bento grid** (staggered reveal, `SpotlightCard` hover) with the remaining README features:
  - **Fast** (links to Act 4), **Real hardware** (IBM Quantum, IonQ, Amazon Braket via `curl`, nothing submitted without confirmation; amber chip: "tested against mock servers, not yet live. We are being honest. It is a feature."),
  - **Python and Jupyter** (`pip install cliq-lang`, `cliq.run("H [0]\nX [0] [1]\n", shots=1000, seed=7)` and its `{'00': 498, '11': 502}`),
  - **Editor tools** (VS Code extension, `cliq lsp` language server, WASM playground),
  - **Learn by doing** (11-chapter guide book, 33 exercises, `cliq check` grades you; a tiny animated terminal shows `✗ Not yet.` becoming `✓ Passed`),
  - **Trustworthy** (3,323 recorded end-to-end cases pin the behaviour, replayed in CI; DOI on Zenodo; CITATION.cff).
- **Effects**: `SplitText` per panel heading; horizontal pin with `containerAnimation` for per-panel inner tweens; bento tiles `gsap.from` with `stagger: 0.06, y: 40, opacity: 0` on enter; `SpotlightCard`; `Marquee` of gate names between A and B that speeds up with scroll velocity (`ScrollVelocity`).
- **Sales lines** (rotating one-liners above the bento): "Side effects include entanglement." / "Not valid with classical computers (they still work, we checked)." / "Batteries not included. Qubits are."

### Act 4. Speed (benchmarks, pinned race, 150vh)

- **Goal**: the credibility moment. Make speed visceral, then be scrupulously fair.
- **Copy**: H2 "**Fast. Embarrassingly fast. (Receipts below.)**" Sub: "One thread, one pinned CPU, median of 3, against Qiskit Aer, Cirq, qsim and Qulacs. Every CLIQ result agrees with Aer. Yes, we checked."
- **Scroll storyboard**: pinned stage with a workload selector driven by scroll (ghz 24, qft 24, random 24, vqe 24). For each, horizontal bars race from 0 to their real time (bars scaled to the slowest); the CLIQ bar is `brand`, others `ink-subtle`; numbers `CountUp`. A toggle (`switch`): **1 thread / all cores**. Data from `benchmarks/results/results.json` (loaded at build; the number shown is `process` time with `sim` time on hover/in the table).
- **Headline numbers available from `RESULTS.md`** (to be re-read at build, listed here only to size the visual): `random`-24, 1 thread, whole process: CLIQ 3.46 s vs Aer 13.87 s vs Qulacs 13.55 s vs Cirq 46.18 s; with all cores CLIQ 1.76 s vs Aer 4.87 s. Peak memory at `random`-24: CLIQ 261 MB vs Aer 335 MB.
- **Honesty element (required)**: a callout in amber: "**Where we lose:** qsim (single precision) is still faster at pure simulation on `random` from 20 qubits (2.15 s vs 3.37 s at 24). We count the whole process, so CLIQ wins every row shown, and we will not pretend otherwise. Methodology and raw data: `benchmarks/`." Link to `/benchmarks`.
- **Effects**: pin + scrub timeline; bars animate `scaleX` from 0 (transform-origin left); `CountUp`; end of the pin releases into the next act with the bars collapsing into a single "0.45 s" big number for `ghz` 24 ("Your coffee is still hot.").
- **Joke**: a tiny stopwatch icon with the caption "Benchmarks run on a pinned CPU, so no cores were stressed in the making of this chart. Several were, but they signed waivers."

### Act 5. Playground ("Try it. We dare you to break it.")

- **Goal**: let people run the real thing without installing anything.
- **Layout**: large framed panel (`surface-1`, 16-px radius): left editor with CLIQ highlighting and live diagnostics, right tabs `State`, `Shots`, `OpenQASM`; example dropdown (from `examples.json`), `Run` and `Share link` buttons, qubit/shot limit shown honestly ("max 22 qubits, 100,000 shots, no VQE `@`; those live in the CLI").
- **Loading**: the 430-KB wasm is fetched on intersection (first scroll within 1 viewport of the section) with a streaming compile; skeleton with the pixel-Q pulsing; if wasm fails, show the static example output and a link to install.
- **Effects**: panel scales from 0.94 and fades in on enter; `StateBars` animate when results arrive; on error, the diagnostic line shakes once (a joke, see below); share links use `?code=` (base64url) so a visitor can send a circuit to a friend.
- **Humour**: placeholder text "Write a circuit. Or paste one from Qiskit and watch us not complain." Error toast: "That is not a gate. That is a vibe." Empty state: "Zero qubits. Truly the most scalable circuit."
- **Implementation note**: reuse `editors/playground/web/cliq.js` and `cliq.wasm` unchanged. CI should copy the wasm into `web/public/` at build (do not commit the 430-KB binary twice; build it in the Pages workflow, section 12).

### Act 6. Install ("Close the deal")

- **Goal**: shortest path to a working `cliq`.
- **Copy**: H2 "**Installation takes about as long as this sentence.**" (will be tuned; hard rule: the claim must be true for the prebuilt binary).
- **UI**: `InstallTabs` with OS auto-detect (`navigator.userAgentData` / UA fallback), default tab matches the visitor:
  - **Prebuilt binary** (Linux x86_64, macOS Apple Silicon / Intel, Windows x86_64; commands from the README incl. the `xattr -d com.apple.quarantine` note),
  - **cargo**: `cargo install --git https://github.com/7Abdoman7/CLIQLang cliq`,
  - **Python**: `pip install cliq-lang` (with the honest note: runs circuits, does not include the `cliq` command),
  - **VS Code**: `code --install-extension 7Abdoman7.cliq-lang`.
  Each command is in a `Terminal` with a `CopyButton`; after copying, a fake terminal prints `cliq` usage and the line "Installed. Your qubits miss you."
- **Effects**: tab indicator slides (`Flip`-style tween); commands type in on tab change; `Magnet` on Copy.
- **Fine print joke** (small, mono): "Terms and conditions: the Born rule. Cancellation policy: you cannot unmeasure a qubit."

### Act 7. Testimonials-style jokes ("What people are definitely saying")

- **Goal**: a breather and the funniest section, clearly fiction (every card has a visible `FICTIONAL` tag, and a footer line "No real people or companies were quoted. Several cats were."). No real brand names; characters are archetypes.
- **Deck** (`Stack`/`CardSwap`, scrubbed through scroll, auto-advances never; one card per scroll tick):
  1. "I replaced a 400-MB environment with one binary. My laptop is humming a different tune." — *Dr. Ada Lovelace-Adjacent, Senior Qubit Whisperer*
  2. "I ran the Bell circuit 1,000 times and got 00 and 11 and nothing else. Spooky. I checked it was not a bug. It is physics." — *A Very Suspicious Physicist*
  3. "My tests went from minutes to seconds, so I have had to find new reasons to take coffee breaks." — *Benchmark-Enjoyer, Probably Overclocked*
  4. "Schrödinger's cat read the docs. Is it fine? We cannot tell until we open the file." — *The Cat*
  5. "I tried to get a quantum advantage. I got a pull request instead." — *A Hopeful Contributor*
  6. "Finally, a language where the error messages tell me the line. I cried, and also measured." — *An Engineer Who Has Seen Things*
- **Effects**: cards in a fanned stack, each flips (`rotationX`) as the next arrives (ScrollTrigger scrub, pin 100vh); a hover tilt follows the cursor (`quickTo`); the `FICTIONAL` stamp slaps in with `back.out` on first view.
- **Why it works**: the joke is the format ("testimonials") and it is also a safe honest-signal: nothing on this section can be mistaken for a claim.

### Act 8. FAQ (quick, accordion, useful and funny)

Short, `accordion`, copy from real README facts. Examples: "Do I need a quantum computer?" (No, it simulates up to 22 qubits in the browser playground and more natively; the hardware path to IBM/IonQ/Braket exists but is still untested on the live services.) "Does it need Java?" (No. It was ported to Rust. One binary.) "Is it really open source?" (MIT.) "Can I cite it?" (Yes, DOI `10.5281/zenodo.25117347` and `CITATION.cff`.) "Why is it called CLIQ?" (Command-line quantum; the click is the sound of a qubit being measured. That second part is a joke.) Final FAQ entry that is also an easter egg trigger (section 7).

### Act 9. Final call to action (pinned 100vh)

- **Copy**: H2 "**Act now. Or do not. Superposition.**" Sub: "CLIQ is free, MIT, and one binary away." Buttons: **Install** and **Star on GitHub**, plus a `cliq>` prompt where the cursor blinks.
- **Effects**: the pixel Q reassembles large (reverse of the hero unstack) behind the heading; confetti of tiny cyan squares (the 15 logo squares, 30 particles max, one burst on first CTA hover, never loops); a `Terminal` types `$ pip install cliq-lang` and `$ cliq bell.cliq` and the two probabilities appear one last time.
- **Footer**: logo lockup, links (GitHub, Releases, PyPI, VS Code Marketplace, Guide book, Walkthrough, CHANGELOG, DOI badge, License), "Built with Rust, React and an unreasonable number of semicolons.", the Born-rule joke, and a "Last measured: <build date>" line.

---

## 6. Effect catalogue (what we use where)

### GSAP

| Plugin / API | Used for |
|---|---|
| `ScrollTrigger` (`pin`, `scrub`, `snap`, `containerAnimation`, `anticipatePin`, `fastScrollEnd`) | Acts 1, 2, 3, 4, 7, 9 |
| `SplitText` (already wired through the React Bits wrapper) | every heading, kicker typing, char-level hover |
| `useGSAP` + `gsap.context` scopes, `contextSafe` handlers | every section; guarantees cleanup on unmount (React 19 StrictMode safe) |
| `gsap.matchMedia()` | desktop pinned versions vs mobile simplified versions; reduced-motion branch |
| `gsap.quickTo`, `gsap.utils.mapRange/clamp/interpolate` | cursor-follow tilt, spotlight, `Magnet` |
| `Flip` | install tab indicator, bento tile reorder on filter (stretch) |
| `DrawSVGPlugin`, `MotionPathPlugin` (free in 3.13+; confirm in the installed `gsap@3.15`) | circuit wires drawing, a photon travelling along the wire in Act 2 |
| `ScrambleTextPlugin` (free) or React Bits `DecryptedText` | the "measure" text scramble, number resolves on collapse |
| `gsap.ticker` | single RAF shared with Lenis (already in `smoothScroll.ts`) |

### Lenis

- Global instance from `lib/smoothScroll.ts`, exposed through a context so components can `lenis.scrollTo(target, { duration: 1.2, easing })`, `lenis.stop()` while a `dialog` or the Cmd+K palette is open, and `lenis.start()` after.
- `prevent` on the playground editor and any scrollable code block (`data-lenis-prevent`) so inner scroll works natively.
- Disabled when `prefers-reduced-motion` is set, and on touch devices use `syncTouch: false` (native feel on mobile) to avoid hijacking.
- Anchor links (`#install`) go through Lenis, update the hash with `history.replaceState`.

### React Bits

Component-to-section map is in section 4. Policy: max 6 distinct React Bits components shipped; WebGL background (`ogl`) is the only heavy one and must pass the budget gate or be replaced by an SVG/CSS equivalent.

### Hover, micro-interactions and cursor

- Custom cursor is **off by default** (accessibility, mobile); a small "cursor dot" only inside the circuit stage.
- Magnetic buttons (max 12-px pull), spotlight tiles, gate-name chips in the marquee lift 2 px on hover and play a tick sound **only if** the visitor opted in to sound (off by default, see easter eggs).
- Link underline draws (`scaleX` 0 to 1, origin left).

---

## 7. Interactive easter eggs and humour

Rules: every egg is discoverable but never in the way, none blocks content, none depends on motion, every one has a keyboard path, all are listed in a hidden "/about-the-jokes" modal opened by the Cmd+K palette (so the site does not hide its own documentation).

| Trigger | What happens |
|---|---|
| **Konami code** (`↑↑↓↓←→←→BA`) | The page "measures": every heading scrambles for a second, a toast says "You observed the website. It collapsed into this one." and the page theme flips to an amber-on-black "CRT" mode (persists until reload). |
| **Click the pixel-Q logo 5 times** | The 15 squares fall like a Tetris-ish pile, then reassemble; toast: "Decoherence! Please do not tell the physicists." |
| **Cmd/Ctrl+K command palette** (`command` component) | Searchable actions: `Install`, `Open playground`, `Copy install command`, `Show benchmarks`, plus jokes: `Superposition` (page tilts and ghost-copies the hero for a second), `Observe the website` (the Konami effect), `Sell me this pen` (opens a modal with a 20-second sales pitch for the pen, in sales voice, ending in the `pip install` line), `Hire a quantum consultant` (links to the GitHub repo issues page, titled "Open an issue, it is cheaper"). |
| **Type `cliq` anywhere on the page (not in a field)** | A tiny terminal slides up from the bottom, with a working mini-REPL against the wasm: `help`, `run` the Bell example, `forward`, `backward`, `draw`, `exit`. It is a real feature disguised as an egg. |
| **Measure button spam (Act 2)** | After 20 clicks, caption becomes "Statistics is fun. Please stop. You have enough data." After 100: "You have rediscovered the law of large numbers." |
| **Scroll to the very bottom, keep scrolling (Lenis overscroll)** | A footer line fades in: "That is all, folks. Go write a circuit." |
| **Idle for 60 s (tab visible)** | The hero Q slowly "decoheres" (opacity pulses at 6 percent) and a toast says "Still there? Your qubits are getting cold." Pauses when the tab is hidden. Reduced-motion: the toast only. |
| **404 page** | Terminal: `$ cliq find-page` → "error: page is in an unobserved state (try measuring a different URL)". |
| **Console message (DevTools)** | ASCII pixel Q plus "You opened the console. Nice. `cliq` is on GitHub if you want to read the source." |
| **Sound** (opt-in switch in the footer, default off) | Soft "tick" on gate placement in Act 2, a low "thud" when a measurement collapses. Muted when `prefers-reduced-motion`. |
| **Hover the version badge** | Tooltip "v2.3.0: 2 is the Java retirement, 3 is the 'we added hardware but have not tested it live' release." (fun, true to CHANGELOG; trimmed in build to match the real release notes). |

Sales-gag inventory (microcopy library, one file `web/src/content/jokes.ts`, each entry tagged with its section so tone stays dialled): "Operators are standing by", "But wait, there is more", "Results may vary", "Not available in stores", "Act now, supplies of 0 and 1 are unlimited", "No credit card required (it is MIT)", "Satisfaction guaranteed or your qubits back".

---

## 8. Technical architecture

```
web/
  index.html            title, meta, OG, favicon (assets/logo/favicon.svg), theme-color #010102
  public/               cliq.wasm, examples.json (copied from editors/playground at build), og.png, 404.html, robots.txt, sitemap.xml
  src/
    main.tsx, App.tsx
    index.css           @theme tokens
    lib/                smoothScroll.ts (exists), motion.ts (easing + durations), copy.ts, platform.ts
    hooks/              useReducedMotion, useLenis, usePlayground, useKonami
    components/
      ui/               shadcn (copied in)
      react-bits/       SplitText (exists), SpotlightCard, CountUp, ...
      sections/         Hero, CircuitDemo, Features, Speed, Playground, Install, Quotes, Faq, FinalCta
    content/            jokes.ts, copy.ts (all marketing text, one place, easy to proofread)
    data/               bench.json (generated), facts.json (generated: version, counts, links)
    workers/            (optional) wasm worker for the playground so the main thread never blocks
  scripts/
    gen-facts.ts        reads Cargo.toml, CHANGELOG, benchmarks/results/results.json, book/ and writes src/data/*.json
```

Notes:

- **Data pipeline.** `scripts/gen-facts.ts` runs in `prebuild`: version from `my-maven-project/rust/app/Cargo.toml`, bench numbers from `benchmarks/results/results.json` (+ derived "where we lose" row, computed, not hand-written), exercise count from `book/exercises/`, test-case count from `my-maven-project/rust/app-cases/`. If a source is missing, the build fails loudly (never ships stale numbers).
- **Circuit demo data.** The Act 2 beats are generated by running the wasm on `docs/examples/02-bell.cliq` (a fixed file in the repo): the stage never shows a number the simulator did not produce.
- **Playground.** `cliq.js` from `editors/playground/web/` is imported as-is; the wasm instance lives in a Web Worker so editing stays at 60 fps even at 22 qubits; results are posted back. The wasm is loaded lazily with `WebAssembly.instantiateStreaming` and cached by the service worker only if one is added (not planned for v1).
- **State.** No global store; React context for Lenis, reduced-motion and sound; URL state for the playground (`?code=`).
- **No backend, no analytics at launch.** If analytics are wanted later, use a cookie-less, privacy-first option and say so in the footer. The old site's contact form is not carried over (a form needs a backend; GitHub Issues is the contact path).
- **SEO / social.** `og:image` from `assets/logo/png/social-preview.png` (exists), per-route titles, JSON-LD `SoftwareApplication` with `license`, `downloadUrl`, `programmingLanguage`; canonical URL; sitemap.
- **TypeScript 7 note.** `package.json` pins `typescript ~7.0.2` and oxlint; keep `tsc -b` in the build script as is and confirm during Phase 0 that GSAP and `@gsap/react` types resolve under it (they ship `.d.ts`).

---

## 9. Accessibility and reduced motion

Target: WCAG 2.2 AA.

- **`prefers-reduced-motion: reduce`** (and a visible "Calm mode" switch in the footer and the Cmd+K palette that toggles the same state):
  - Lenis not initialised; native scroll.
  - No pinned sequences: every pinned act renders as a normal, vertical, static layout (Act 2 shows five labelled cards; Act 4 shows a static table + bars at their final width; Act 3 is the bento only, no horizontal rail).
  - `SplitText` already short-circuits (it reveals immediately on reduced motion); other animated components reuse `useReducedMotion` and render the end state.
  - No parallax, no marquee motion, no confetti, no idle "decoherence", no background WebGL (static SVG gradient instead). Toasts and the console egg are still available.
  - Implemented once through `gsap.matchMedia()` with a `(prefers-reduced-motion: reduce)` branch, plus a CSS `@media` fallback that removes transitions.
- **Keyboard**: logical tab order, visible 2-px `brand` focus rings with offset, skip link to `#main`, the Measure button, playground editor (with an `Esc` to leave the editor), InstallTabs (arrow keys), Cmd+K palette (focus trap, `Esc` closes), and all easter eggs reachable by keyboard (`cliq` typing works with focus outside inputs only).
- **Screen readers**: headings are real `h1` to `h3` in order; the split-text spans are visually split but the original text is the accessible name (verify GSAP `SplitText` `aria-label` handling, the wrapper's `Tag key={text}` renders the plain string so the text is present; add `aria-label` if needed). The circuit demo has a text alternative (`aria-live="polite"` caption that narrates each beat, and a "Skip demo" link). Benchmarks have a real `<table>`; the bars are decorative (`aria-hidden`) and the table is the source of truth. Testimonials are marked "Fictional" in text, not only visually.
- **Colour**: all body text at least 4.5:1 on its surface (`ink-subtle` `#8a8f98` on `#0f1011` is about 5.6:1, verify in Phase 0 with a script, `ink-tertiary` is decoration only); never colour alone (benchmark winner has a label and an icon).
- **Motion safety**: no flashing above 3 per second; the Konami "CRT" effect has no strobe; autoplaying motion stops after 5 s or on scroll (WCAG 2.2.2).
- **Touch / mobile**: 44-px targets, no hover-only information (every tooltip content is also in the page text), native scroll on touch (Lenis `syncTouch: false`).
- **Test**: axe-core in Playwright for every route, plus a manual VoiceOver / NVDA pass in Phase 7.

---

## 10. Performance budget

Targets (Lighthouse mobile, simulated Moto G Power, 4G): **Performance 90+, Accessibility 100, Best Practices 100, SEO 100.**

| Metric | Budget |
|---|---|
| LCP | under 2.0 s (H1 text, not an image or WebGL canvas) |
| CLS | under 0.05 (reserve space for the hero terminal, fonts `font-display: swap` + size-adjusted fallback) |
| INP | under 200 ms |
| TBT | under 150 ms |
| JS (gzipped, entry + sections, before playground) | under 180 KB |
| CSS (gzipped) | under 20 KB |
| Fonts | Geist variable subset latin only, 2 files max (about 60 KB total), preloaded |
| Images | one `og.png`, logo is inline SVG; no raster hero |
| Playground | wasm 436 KB (about 430 KB) plus about 25 KB JS, loaded lazily on intersection, never in the critical path |
| Background WebGL | lazy, under 80 KB extra, off on mobile / low-power / reduced-motion |
| GSAP | tree-shaken: `gsap` core + `ScrollTrigger` + `SplitText` + 2 to 3 plugins (about 70 KB gzip), registered once |
| Frame budget | 60 fps on a mid-range laptop during pinned sequences; no scroll handler does layout reads |

Tactics: route and section code-splitting (`React.lazy` for Playground, BenchRace data, Quotes), `content-visibility: auto` for off-screen non-pinned sections, `will-change` only during an active tween (set and clear in the tween callbacks, the existing `SplitText` does this), `ScrollTrigger.refresh()` after fonts load (`document.fonts.ready`) and after the wasm panel changes height, image dimensions always set, `fetchpriority` on the font, preconnect nothing external (no third-party requests at all in v1, which also removes the cookie-banner question).

CI gate: Lighthouse CI on the built `dist/` for `/` and `/playground` fails the PR below the targets above; a bundle-size check fails above the JS budget (`size-limit`). Both are added in Phase 7.

---

## 11. Phased build order and estimates

Estimates are focused-engineering days for one developer using Claude for assistance, including review. They assume the plan is accepted as is; a content rewrite round is extra.

| Phase | Work | Output | Est. |
|---|---|---|---|
| **0. Foundations** | Re-fetch the Linear DESIGN.md entry and confirm `web/DESIGN.md`; add tokens to `index.css` (dark only), Geist Mono, base layout, nav, footer, `Section` primitives; `useReducedMotion`, `useLenis`; shadcn adds; set up React Bits source (registry or paste); decide router; typed content files; `gen-facts.ts` skeleton; oxlint + `tsc -b` green; dev server runs. | Empty but beautiful shell, design tokens, CI build | 1.5 d |
| **1. Hero + loader** | Pixel-Q assembly from the real logo SVG, hero H1 and terminal, background, unstack-on-scroll, nav behaviours, scroll progress. | Act 0 and Act 1 shippable | 2 d |
| **2. Circuit demo (the signature)** | `CircuitCanvas`, `StateBars`, 5-beat scrubbed pin, Measure interaction, wasm-driven numbers, static fallback. Highest risk, built second on purpose. | Act 2 | 3 to 4 d |
| **3. Features** | Horizontal pinned rail, bento, spotlight, marquee, mini-terminals, Python card, hardware card with honest chip. | Act 3 | 2.5 d |
| **4. Speed** | `gen-facts` bench pipeline, `BenchRace`, pin sequence, 1-thread / all-cores switch, "where we lose" callout, `/benchmarks` page. | Act 4 and route | 2.5 d |
| **5. Playground** | Worker-based wasm host, editor, diagnostics, tabs, share link, `/playground` route, limits UI, error handling. | Act 5 and route | 3 d |
| **6. Install, quotes, FAQ, final CTA, footer** | `InstallTabs` with OS detection, copy flow, fictional deck, accordion, closing pin and confetti, footer. | Acts 6 to 9 | 3 d |
| **7. Humour layer + polish** | Cmd+K palette, Konami, logo clicks, `cliq` mini-REPL, console message, 404, sound switch, microcopy pass (`jokes.ts`), motion tuning of every timeline. | Easter eggs, final copy | 2 d |
| **8. Accessibility + performance hardening** | axe, keyboard and screen-reader pass, reduced-motion QA, Lighthouse CI, size-limit, cross-browser (Chrome, Firefox, Safari incl. iOS), real-device mobile pass. | Budget green | 2 d |
| **9. Deploy + launch** | Pages workflow, base path, SPA fallback, OG, sitemap, retire old `website/`, README link, release note. | Live site | 1 d |
| | **Total** | | **about 22 to 24 working days** (4.5 to 5 calendar weeks solo; about 3 weeks with a second person on Phases 5 to 7) |

Order rationale: shell, then hero (sets the tone), then the signature demo (the riskiest and most
valuable), then breadth, then credibility, then interactivity, then humour on top of a working site (jokes
are cheap to add and expensive to untangle). A deployable, honest MVP exists after Phase 4 (hero, demo,
features, speed, install link) if a faster launch is wanted; Phases 5 to 7 are the "wow" layers.

Definition of done for each phase: `npm run build` and `npm run lint` pass, the section has a reduced-motion
variant, the section passes the budget locally, and a screenshot or short recording is attached to the PR.

---

## 12. Deployment: GitHub Pages

Repo: `7Abdoman7/CLIQLang`; the site is served at <https://cliqlang.org/> (since Dec 2026; the plan below assumed `https://7abdoman7.github.io/CLIQLang/`).

- **Vite base**: set `base: '/CLIQLang/'` in `web/vite.config.ts` (or `'/'` if a custom domain is attached later); all asset URLs through `import.meta.env.BASE_URL`; the router uses the same base.
- **Workflow** `.github/workflows/pages.yml` (new, on push to `main` when `web/**`, `editors/playground/**`, `benchmarks/results/**` or `docs/examples/**` change, plus `workflow_dispatch`):
  1. checkout, setup-node 22, `npm ci` in `web/`;
  2. build the wasm with the existing playground script (`rustup target add wasm32-unknown-unknown`, `editors/playground/build.sh`), copy `cliq.wasm` and `examples.json` into `web/public/`;
  3. `npm run build` (runs `gen-facts` then `tsc -b && vite build`);
  4. Lighthouse CI and size-limit as gates (Phase 8);
  5. `actions/upload-pages-artifact` from `web/dist`, `actions/deploy-pages`, with `permissions: pages: write, id-token: write` and the `github-pages` environment.
- **Settings** (must be done by a repo admin, not code): Settings, Pages, Source "GitHub Actions".
- **SPA fallback**: copy `index.html` to `404.html` in the build (or use hash routing) so `/CLIQLang/playground` works on refresh.
- **Old site**: `website/` is a static site that redirects to `website/website/index.html`. Plan: keep it until the new site is live, then delete it in the launch PR and leave a one-line pointer in the README; keep the developer bio as a short "Built by" strip in the footer and link to the author's own page. Check how the old site is currently published (it may be using a branch-based Pages source, which must be switched to Actions at the same time) before merging.
- **Previews**: PRs build and upload the `dist` as an artifact; optional per-PR preview deploys are out of scope for v1.
- **Custom domain** (optional later): `CNAME` file in `web/public/`, base back to `/`.
- **Release coupling**: `RELEASING.md` gets one line: "the site's version number and benchmark section regenerate on the next Pages build". No manual number edits.

---

## 13. Risks, open questions and non-goals

**Risks**

1. **Pinned sequences on mobile and Safari.** ScrollTrigger pins on iOS Safari are the usual source of jank. Mitigation: `gsap.matchMedia()` gives mobile a non-pinned variant (vertical, one-shot reveals), tested on a real iPhone in Phase 8.
2. **WebGL background vs budget.** First thing cut if LCP or TBT slips; the design must stand without it (it does, the surface and type carry it).
3. **Humour fatigue.** Dials per section (section 1) and a "Calm mode" keep it from tipping into noise; copy gets a read-aloud pass before launch.
4. **Honest-claims drift.** Numbers are generated, the "where we lose" row is computed, hardware status is a single flag in `facts.json` that flips the amber chip when live tests are done (so the copy cannot outlive the truth).
5. **Plugin availability / licensing.** GSAP plugins (`SplitText`, `DrawSVG`, `ScrambleText`, `MotionPath`, `Flip`) were made free under GSAP's standard licence from 3.13; confirm against the installed `gsap@3.15.1` licence text in Phase 0 before relying on them.
6. **React Bits components pulled in wholesale** can bring heavy deps (`ogl`, `three`). Policy: copy one component, inspect imports, measure, keep or replace.
7. **TypeScript 7 / Vite 8 / Tailwind 4 / React 19 are all very new**; if a tooling issue appears, pin to the last known-good minor rather than rewriting.

**Open questions for the owner** (none blocks Phase 0 to 2; defaults in brackets):

- Keep the "Quentin the salesman" persona as an on-page character with a face/avatar, or voice only? [voice only; no avatar]
- Is a sound layer wanted at all? [opt-in, off by default, can be cut]
- Light theme? [no, dark only for v1]
- Custom domain? [not now]
- Include the developer bio / contact from the old site? [short "Built by" footer strip; no form]
- Analytics? [none at launch]

**Non-goals for v1**: a docs portal (the guide book and Walkthrough stay on GitHub), a blog, user accounts, a
server, i18n, an online circuit editor with persistence beyond `?code=`, VQE in the browser (the wasm wrapper
has no `@` knobs), pricing or sales funnels of any real kind.

---

## 14. Sources

- Product facts: `README.md`, `CHANGELOG.md` (2.3.0), `benchmarks/RESULTS.md`, `editors/playground/README.md`, `book/`, `docs/examples/`.
- Existing tooling: `web/package.json`, `web/src/lib/smoothScroll.ts`, `web/src/components/SplitText.tsx`, `web/components.json`, `web/DESIGN.md`.
- Logo: `assets/logo/` (and `scripts/make_logo.py` for regeneration).
- Design reference: awesome-design-md by VoltAgent (MIT), https://github.com/VoltAgent/awesome-design-md, the Linear entry (already at `web/DESIGN.md`). CLIQ keeps its own blue identity (`#2563EB`, `#7DD3FC`); only layout, type and spacing ideas are taken.
- Knowledge graph: `graphify-out/graph.json` (queried for the playground and its wasm wrapper).
