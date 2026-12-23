// Point clouds the background particles take, one per part of the page. Every shape is a function that
// returns `n` points (x, y, z) in a box of about -1 to 1.
import mark from '@/data/mark.json'

export type ShapeName = 'bloch' | 'pair' | 'logo' | 'wave' | 'knot' | 'helix' | 'cat' | 'question' | 'orbital' | 'book' | 'cup'

const TAU = Math.PI * 2
const rnd = (a = 1) => (Math.random() * 2 - 1) * a

/** The sphere every textbook draws: equator, two meridians, the axis and a state arrow. */
function bloch(i: number, n: number): [number, number, number] {
  const k = i / n
  const a = Math.random() * TAU
  if (k < 0.16) return [Math.cos(a), rnd(0.008), Math.sin(a)]
  if (k < 0.3) return [Math.cos(a), Math.sin(a), rnd(0.008)]
  if (k < 0.42) return [rnd(0.008), Math.cos(a), Math.sin(a)]
  if (k < 0.47) return [rnd(0.006), rnd(1.18), rnd(0.006)]
  if (k < 0.55) {
    // the state vector, at 45 degrees, with a small blob at its tip
    const t = Math.random()
    const tip = t > 0.7 ? 0.05 : 0.008
    const r = t > 0.7 ? 1 : t / 0.7
    return [r * 0.61 + rnd(tip), r * 0.6 + rnd(tip), r * 0.52 + rnd(tip)]
  }
  const y = 1 - 2 * Math.random()
  const s = Math.sqrt(1 - y * y)
  return [Math.cos(a) * s, y, Math.sin(a) * s]
}

/** Two spheres and the thread between them: a Bell pair. */
function pair(i: number, n: number): [number, number, number] {
  if (i / n < 0.18) {
    const t = Math.random() * 2 - 1
    const strand = i % 2 ? 0 : Math.PI
    const w = 0.13 * (1 - Math.abs(t) * 0.5)
    return [t * 0.62, Math.sin(t * 9 + strand) * w, Math.cos(t * 9 + strand) * w]
  }
  const y = 1 - 2 * Math.random()
  const s = Math.sqrt(1 - y * y)
  const a = Math.random() * TAU
  const side = i % 2 ? 1 : -1
  return [side * 0.95 + Math.cos(a) * s * 0.42, y * 0.42, Math.sin(a) * s * 0.42]
}

/** The front squares of the pixel Q, with some depth. */
function logo(): [number, number, number] {
  const rects = mark as [number, number, string][]
  const layer = Math.random() < 0.6 ? 5 : Math.floor(Math.random() * 6)
  const [x, y] = rects[layer * 15 + Math.floor(Math.random() * 15)]
  return [(x + Math.random() * 14.5) / 41 - 1, 1 - (y + Math.random() * 14.5) / 41, (layer - 2.5) * 0.09]
}

/** Interference on a plane. */
function wave(): [number, number, number] {
  const x = rnd(1.9)
  const z = rnd(1.2)
  const d1 = Math.hypot(x - 0.7, z)
  const d2 = Math.hypot(x + 0.7, z)
  return [x, (Math.cos(d1 * 11) + Math.cos(d2 * 11)) * 0.11 - 0.1, z]
}

/** A (2,3) torus knot. */
function knot(): [number, number, number] {
  const t = Math.random() * TAU
  const r = 0.62 + 0.26 * Math.cos(3 * t)
  return [r * Math.cos(2 * t) + rnd(0.06), r * Math.sin(2 * t) + rnd(0.06), 0.34 * Math.sin(3 * t) + rnd(0.06)]
}

function helix(i: number): [number, number, number] {
  const y = rnd(1.2)
  const a = y * 5
  if (i % 5 === 0) {
    const t = rnd(0.5)
    const step = Math.round(y * 9) / 9
    return [Math.cos(step * 5) * t, step, Math.sin(step * 5) * t]
  }
  const s = i % 2 ? 0 : Math.PI
  return [Math.cos(a + s) * 0.5 + rnd(0.02), y, Math.sin(a + s) * 0.5 + rnd(0.02)]
}

/** Three shells of an orbital, tilted against each other. */
function orbital(i: number): [number, number, number] {
  const a = Math.random() * TAU
  if (i % 7 === 0) return [rnd(0.13), rnd(0.13), rnd(0.13)]
  const tilt = ((i % 3) * Math.PI) / 3
  const x = Math.cos(a)
  const y = Math.sin(a) * 0.34 + rnd(0.012)
  return [x * Math.cos(tilt) - y * Math.sin(tilt), x * Math.sin(tilt) + y * Math.cos(tilt), Math.sin(a) * 0.8]
}

/** An open book: two curved pages with lines of text on them, and the edges. */
function book(i: number): [number, number, number] {
  const side = i % 2 ? 1 : -1
  let u = Math.random() // from the spine to the edge
  let v = rnd(0.72)
  const kind = i % 10
  if (kind < 3) { if (kind) v = 0.72 * (kind === 1 ? 1 : -1); else u = Math.random() < 0.3 ? 0 : 1 }
  else { u = 0.14 + u * 0.72; v = (Math.round(((v + 0.72) / 1.44) * 8) / 8) * 1.2 - 0.6 }
  return [side * u * 1.05 + rnd(0.006), v + Math.sin(u * Math.PI) * 0.12 + rnd(0.006), Math.sin(u * Math.PI) * 0.16]
}

/** Points sampled from something drawn on a 2D canvas. */
function drawn(n: number, draw: (c: CanvasRenderingContext2D, size: number) => void): [number, number, number][] {
  const size = 200
  const cv = document.createElement('canvas')
  cv.width = cv.height = size
  const c = cv.getContext('2d', { willReadFrequently: true })
  if (!c) return Array.from({ length: n }, (_, i) => bloch(i, n))
  c.fillStyle = c.strokeStyle = '#fff'
  draw(c, size)
  const px = c.getImageData(0, 0, size, size).data
  const on: [number, number][] = []
  for (let y = 0; y < size; y++) for (let x = 0; x < size; x++) if (px[(y * size + x) * 4 + 3] > 120) on.push([x, y])
  if (!on.length) return Array.from({ length: n }, (_, i) => bloch(i, n))
  return Array.from({ length: n }, () => {
    const [x, y] = on[Math.floor(Math.random() * on.length)]
    return [(x + Math.random()) / (size / 2) - 1, 1 - (y + Math.random()) / (size / 2), rnd(0.07)]
  })
}

/** Schrödinger's. Its status is deliberately not documented. */
const cat = (c: CanvasRenderingContext2D) => {
  c.lineWidth = 5
  c.lineJoin = c.lineCap = 'round'
  c.beginPath()
  c.moveTo(38, 100)
  c.lineTo(34, 26)
  c.quadraticCurveTo(60, 40, 76, 56)
  c.quadraticCurveTo(100, 50, 124, 56)
  c.quadraticCurveTo(140, 40, 166, 26)
  c.lineTo(162, 100)
  c.bezierCurveTo(170, 150, 130, 172, 100, 172)
  c.bezierCurveTo(70, 172, 30, 150, 38, 100)
  c.stroke()
  // one eye open, one eye crossed out: both states at once
  c.beginPath()
  c.ellipse(72, 102, 11, 14, 0, 0, TAU)
  c.fill()
  c.beginPath()
  c.moveTo(118, 91); c.lineTo(138, 113)
  c.moveTo(138, 91); c.lineTo(118, 113)
  c.stroke()
  c.beginPath()
  c.moveTo(93, 126); c.lineTo(107, 126); c.lineTo(100, 134); c.closePath()
  c.fill()
  c.lineWidth = 3.5
  c.beginPath()
  c.moveTo(100, 134); c.quadraticCurveTo(98, 146, 86, 144)
  c.moveTo(100, 134); c.quadraticCurveTo(102, 146, 114, 144)
  for (const [x, d] of [[60, -1], [140, 1]]) for (const k of [-7, 2, 11]) { c.moveTo(x, 130 + k * 0.6); c.lineTo(x + d * 46, 124 + k * 1.6) }
  c.stroke()
}

/** Coffee. The energy source behind every commit. */
const cup = (c: CanvasRenderingContext2D) => {
  c.lineWidth = 6
  c.lineJoin = c.lineCap = 'round'
  c.beginPath()
  c.moveTo(38, 84); c.lineTo(138, 84)
  c.bezierCurveTo(138, 140, 124, 160, 104, 160)
  c.lineTo(72, 160)
  c.bezierCurveTo(52, 160, 38, 140, 38, 84)
  c.moveTo(137, 98); c.bezierCurveTo(178, 90, 176, 138, 128, 136)
  c.moveTo(26, 178); c.lineTo(150, 178)
  for (const x of [64, 88, 112]) { c.moveTo(x, 66); c.bezierCurveTo(x - 14, 52, x + 14, 38, x, 22) }
  c.stroke()
}

const question = (c: CanvasRenderingContext2D, size: number) => {
  c.font = `600 ${size * 0.98}px "Geist Variable", sans-serif`
  c.textAlign = 'center'
  c.textBaseline = 'middle'
  c.fillText('?', size / 2, size * 0.54)
}

export function makeShape(name: ShapeName, n: number): Float32Array {
  const out = new Float32Array(n * 3)
  const one: Partial<Record<ShapeName, (i: number, n: number) => [number, number, number]>> = { bloch, pair, logo, wave, knot, helix, orbital, book }
  const f = one[name]
  const pts = f ? null : drawn(n, name === 'cat' ? cat : name === 'cup' ? cup : question)
  for (let i = 0; i < n; i++) out.set(f ? f(i, n) : pts![i], i * 3)
  return out
}
