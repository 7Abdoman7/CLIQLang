// Writes src/data/facts.json from the repo's own files (Cargo.toml, benchmark JSON, book, test cases).
// If a source file is missing (for example when only web/ is checked out) the committed
// facts.json is kept as is, so a build never fails on a partial checkout.
import { existsSync, readFileSync, readdirSync, writeFileSync } from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const here = path.dirname(fileURLToPath(import.meta.url))
const root = path.resolve(here, '../..')
const out = path.resolve(here, '../src/data/facts.json')
const need = ['my-maven-project/rust/app/Cargo.toml', 'benchmarks/results/results.json', 'benchmarks/results-threads/results.json']
if (need.some((p) => !existsSync(path.join(root, p)))) {
  console.log('gen-facts: repo sources not found, keeping committed src/data/facts.json')
  process.exit(0)
}
const read = (p) => readFileSync(path.join(root, p), 'utf8')
const version = /^version\s*=\s*"([^"]+)"/m.exec(read(need[0]))[1]
const tools = ['cliq', 'qiskit-aer', 'cirq', 'qsim', 'qulacs']
const names = { cliq: 'CLIQ', 'qiskit-aer': 'Qiskit Aer', cirq: 'Cirq', qsim: 'qsim', qulacs: 'Qulacs' }
const pick = (file, toolList, q = 24) => {
  const runs = JSON.parse(read(file)).runs
  const res = {}
  for (const w of ['ghz', 'qft', 'random', 'vqe']) {
    res[w] = toolList.map((t) => {
      const r = runs.find((x) => x.tool === t && x.workload === w && x.qubits === q && x.status === 'ok')
      return r ? { tool: t, name: names[t], process: r.wall_s_median, sim: r.sim_s_median, rss: r.max_rss_mb_median } : null
    }).filter(Boolean)
  }
  return res
}
// time and memory at every qubit count, for the scaling chart; a missing timing stays null
const curves = (file, toolList) => {
  const runs = JSON.parse(read(file)).runs
  return Object.fromEntries(['ghz', 'qft', 'random', 'vqe'].map((w) => [w, toolList.map((t) => ({
    tool: t, name: names[t],
    points: runs.filter((x) => x.tool === t && x.workload === w && x.status === 'ok').sort((a, b) => a.qubits - b.qubits)
      .map((x) => ({ q: x.qubits, process: x.wall_s_median, sim: x.sim_s_median ?? null, rss: x.max_rss_mb_median })),
  }))]))
}
const oneThread = pick(need[1], tools)
const allCores = pick(need[2], ['cliq', 'qiskit-aer'])
const machine = JSON.parse(read(need[1])).machine
const count = (dir, re) => (existsSync(path.join(root, dir)) ? readdirSync(path.join(root, dir)).filter((f) => re.test(f)).length : null)
const old = existsSync(out) ? JSON.parse(readFileSync(out, 'utf8')) : {}
const scaling = { oneThread: curves(need[1], tools), allCores: curves(need[2], ['cliq', 'qiskit-aer']) }
const facts = {
  version,
  benchmark: { qubits: 24, cpu: machine.cpu, logicalCpus: machine.logical_cpus, repeats: machine.repeats, oneThread, allCores, scaling },
  chapters: count('book', /^\d\d-.*\.md$/) ?? old.chapters,
  cases: count('my-maven-project/rust/app-cases', /\.toml$/) ?? old.cases,
  exercises: existsSync(path.join(root, 'book/exercises'))
    ? readdirSync(path.join(root, 'book/exercises'), { recursive: true }).filter((f) => String(f).endsWith('.cliq')).length
    : old.exercises,
}
// where CLIQ is not the fastest at simulation alone: computed, never typed
facts.benchmark.simLosses = Object.entries(oneThread).flatMap(([w, rows]) => {
  const c = rows.find((r) => r.tool === 'cliq')
  const best = rows.reduce((a, b) => (b.sim < a.sim ? b : a))
  return best.tool !== 'cliq' ? [{ workload: w, winner: best.name, winnerSim: best.sim, cliqSim: c.sim }] : []
})
writeFileSync(out, JSON.stringify(facts, null, 2) + '\n')
console.log(`gen-facts: v${version}, ${facts.benchmark.simLosses.length} sim-only losses`)
