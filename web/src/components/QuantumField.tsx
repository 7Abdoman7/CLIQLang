import { useEffect, useRef } from 'react'
import { makeShape, type ShapeName } from '@/lib/shapes'
import { useStill } from '@/lib/motion'

/** Which shape each section shows, where it sits (x, y in clip space), how big and how bright. */
type Scene = { shape: ShapeName; x: number; y: number; size: number; alpha: number }
const SCENES: Record<string, Scene> = {
  top: { shape: 'bloch', x: 0, y: 0.06, size: 1.22, alpha: 0.85 },
  demo: { shape: 'pair', x: 0.42, y: 0.6, size: 0.62, alpha: 0.75 },
  guide: { shape: 'book', x: 0, y: 0.62, size: 0.8, alpha: 0.8 },
  why: { shape: 'logo', x: 0.62, y: 0.1, size: 0.9, alpha: 0.6 },
  speed: { shape: 'wave', x: 0, y: -0.25, size: 1.5, alpha: 0.5 },
  playground: { shape: 'knot', x: 0.6, y: 0.2, size: 1, alpha: 0.75 },
  install: { shape: 'helix', x: 0.68, y: 0, size: 1.05, alpha: 0.7 },
  quotes: { shape: 'cat', x: 0.6, y: 0.42, size: 0.72, alpha: 0.85 },
  about: { shape: 'orbital', x: 0.62, y: 0.42, size: 0.6, alpha: 0.65 },
  faq: { shape: 'question', x: 0.66, y: 0, size: 0.95, alpha: 0.75 },
  cta: { shape: 'logo', x: 0, y: 0.05, size: 1.15, alpha: 0.6 },
}
/** Behind the guide book: faint, so that the lesson stays the thing you read. */
const READING: Scene = { shape: 'orbital', x: 0.75, y: 0, size: 1.1, alpha: 0.22 }
/** The first thing to form, before the hero's sphere. */
const INTRO: Scene = { shape: 'logo', x: 0, y: 0.1, size: 1.15, alpha: 0.9 }
const INTRO_SECONDS = 2.6

const VERT = `
attribute vec3 aFrom, aTo;
attribute vec4 aSeed;             // phase, delay, size, kind (dust when > 0.8)
uniform float uTime, uMix, uAspect, uDpr, uSize, uCollapse, uAlpha;
uniform vec2 uCentre, uMouse, uTilt;
uniform vec3 uShock;              // x, y, age
varying float vA, vHue;

void main() {
  float dust = step(0.8, aSeed.w);
  float t = clamp((uMix - aSeed.y * 0.45) / 0.55, 0.0, 1.0);
  t = t * t * (3.0 - 2.0 * t);
  vec3 p = mix(aFrom, aTo, t);
  // off the straight path while it travels
  float mid = sin(t * 3.14159) * (1.0 - dust);
  p += mid * 0.35 * vec3(sin(aSeed.x * 7.0), cos(aSeed.x * 5.0), sin(aSeed.x * 3.0));
  p += 0.012 * vec3(sin(uTime * 0.9 + aSeed.x * 6.0), cos(uTime * 0.7 + aSeed.x * 9.0), sin(uTime * 0.8 + aSeed.x * 4.0));

  float ay = uTilt.x + (1.0 - dust) * sin(uTime * 0.22) * 0.55;
  float ax = uTilt.y + (1.0 - dust) * 0.16;
  p.xz = mat2(cos(ay), -sin(ay), sin(ay), cos(ay)) * p.xz;
  p.yz = mat2(cos(ax), -sin(ax), sin(ax), cos(ax)) * p.yz;

  p *= 1.0 - uCollapse * (0.985 - 0.05 * aSeed.z);
  float depth = 3.0 / (3.0 - p.z);
  // shapes keep their proportions; dust fills the window
  float unit = min(1.0, uAspect) * 0.62 * uSize;
  vec2 shape = vec2(p.x / uAspect, p.y) * unit * depth + uCentre;
  vec2 fill = vec2(p.x, p.y) * depth * 1.05;
  fill.y = mod(fill.y + uTime * (0.006 + 0.012 * aSeed.z) + 1.2, 2.4) - 1.2;
  vec2 s = mix(shape, fill, dust);

  // the cursor pushes particles aside and swirls them a little
  vec2 d = (s - uMouse) * vec2(uAspect, 1.0);
  float r = length(d) + 1e-4;
  float push = exp(-r * r * 42.0) * 0.085;
  s += (d / r * push + vec2(-d.y, d.x) / r * push * 0.65) / vec2(uAspect, 1.0);

  // a click sends a ring through the field
  vec2 e = (s - uShock.xy) * vec2(uAspect, 1.0);
  float q = length(e) + 1e-4;
  float ring = exp(-pow((q - uShock.z * 1.5) * 9.0, 2.0)) * exp(-uShock.z * 1.7);
  s += e / q * ring * 0.16 / vec2(uAspect, 1.0);

  gl_Position = vec4(s, 0.0, 1.0);
  float twinkle = 0.72 + 0.28 * sin(uTime * (0.8 + aSeed.z) + aSeed.x * 40.0);
  gl_PointSize = uDpr * depth * (1.35 + 1.9 * aSeed.z * aSeed.z + 0.7 * dust * step(0.93, aSeed.z)) * (1.0 + ring * 1.6 + push * 9.0);
  vA = mix(uAlpha, 0.5, dust) * twinkle * clamp(depth * 1.1 - 0.35, 0.18, 1.0) * (1.0 + push * 9.0 + ring * 1.4);
  vHue = clamp(aSeed.z * 0.8 + push * 8.0 + ring, 0.0, 1.0);
}`

const FRAG = `
precision mediump float;
varying float vA, vHue;
void main() {
  vec2 c = gl_PointCoord - 0.5;
  float a = smoothstep(0.5, 0.12, length(c));
  vec3 col = mix(vec3(0.23, 0.51, 0.96), vec3(0.49, 0.83, 0.99), smoothstep(0.0, 0.6, vHue));
  col = mix(col, vec3(1.0), smoothstep(0.75, 1.0, vHue));
  gl_FragColor = vec4(col * a * vA, a * vA);
}`

const TRAVEL = 1.7 // seconds to change shape

export function QuantumField() {
  const canvas = useRef<HTMLCanvasElement>(null)
  const still = useStill()

  useEffect(() => {
    const cv = canvas.current!
    const gl = cv.getContext('webgl', { alpha: true, antialias: false, powerPreference: 'low-power' })
    if (!gl) return // the page works without it

    const program = gl.createProgram()!
    for (const [type, src] of [[gl.VERTEX_SHADER, VERT], [gl.FRAGMENT_SHADER, FRAG]] as const) {
      const s = gl.createShader(type)!
      gl.shaderSource(s, src)
      gl.compileShader(s)
      if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) { console.warn('particles off:', gl.getShaderInfoLog(s)); return }
      gl.attachShader(program, s)
    }
    gl.linkProgram(program)
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) return
    gl.useProgram(program)

    const small = window.innerWidth < 768
    const n = small ? 3200 : 11000
    const seeds = new Float32Array(n * 4).map(() => Math.random())
    const isDust = (i: number) => seeds[i * 4 + 3] >= 0.8
    const dust = new Float32Array(n * 3).map((_, i) => (i % 3 === 2 ? Math.random() * 1.6 - 0.8 : Math.random() * 2.4 - 1.2))
    const cache = new Map<ShapeName, Float32Array>()
    const shape = (name: ShapeName) => {
      let s = cache.get(name)
      if (!s) {
        s = makeShape(name, n)
        for (let i = 0; i < n; i++) if (isDust(i)) s.set(dust.subarray(i * 3, i * 3 + 3), i * 3)
        cache.set(name, s)
      }
      return s
    }

    const buffer = (name: string, size: number, data: Float32Array) => {
      const b = gl.createBuffer()
      gl.bindBuffer(gl.ARRAY_BUFFER, b)
      gl.bufferData(gl.ARRAY_BUFFER, data, gl.DYNAMIC_DRAW)
      const loc = gl.getAttribLocation(program, name)
      gl.enableVertexAttribArray(loc)
      gl.vertexAttribPointer(loc, size, gl.FLOAT, false, 0, 0)
      return (next: Float32Array) => { gl.bindBuffer(gl.ARRAY_BUFFER, b); gl.bufferSubData(gl.ARRAY_BUFFER, 0, next) }
    }
    // the first shape gathers out of the dust
    let from = still ? shape('bloch').slice() : new Float32Array(n * 3).map(() => Math.random() * 3 - 1.5)
    for (let i = 0; i < n; i++) if (isDust(i)) from.set(dust.subarray(i * 3, i * 3 + 3), i * 3)
    let to = shape(still ? 'bloch' : 'logo')
    const setFrom = buffer('aFrom', 3, from)
    const setTo = buffer('aTo', 3, to)
    buffer('aSeed', 4, seeds)

    const u = (k: string) => gl.getUniformLocation(program, k)
    const loc = { time: u('uTime'), mix: u('uMix'), aspect: u('uAspect'), dpr: u('uDpr'), size: u('uSize'), collapse: u('uCollapse'), alpha: u('uAlpha'), centre: u('uCentre'), mouse: u('uMouse'), tilt: u('uTilt'), shock: u('uShock') }
    gl.enable(gl.BLEND)
    gl.blendFunc(gl.ONE, gl.ONE)

    let aspect = 1
    const resize = () => {
      const dpr = Math.min(window.devicePixelRatio || 1, small ? 1.5 : 1.75)
      cv.width = Math.round(window.innerWidth * dpr)
      cv.height = Math.round(window.innerHeight * dpr)
      gl.viewport(0, 0, cv.width, cv.height)
      aspect = window.innerWidth / Math.max(1, window.innerHeight)
      gl.uniform1f(loc.aspect, aspect)
      gl.uniform1f(loc.dpr, dpr)
      if (still) requestAnimationFrame(() => draw(0))
    }

    let scene = still ? SCENES.top : INTRO
    const view = { ...scene }
    let mix = still ? 1 : 0
    const mouse = { x: 9, y: 9, tx: 9, ty: 9, px: 0, py: 0 }
    const shock = { x: 9, y: 9, age: 9 }
    let collapse = -1

    const change = (next: Scene) => {
      if (next === scene) return
      const same = next.shape === scene.shape
      scene = next
      if (same) return
      // start from wherever the particles are now (same easing as the shader)
      const now = new Float32Array(n * 3)
      for (let i = 0; i < n; i++) {
        let t = Math.min(1, Math.max(0, (mix - seeds[i * 4 + 1] * 0.45) / 0.55))
        t = t * t * (3 - 2 * t)
        for (let k = i * 3; k < i * 3 + 3; k++) now[k] = from[k] + (to[k] - from[k]) * t
      }
      from = now
      to = shape(next.shape)
      setFrom(from)
      setTo(to)
      mix = still ? 1 : 0
    }

    /** The scene of the section across the middle of the window. */
    const pickScene = () => {
      const y = window.innerHeight * 0.5
      let found: Scene | null = null
      for (const id in SCENES) {
        const r = document.getElementById(id)?.getBoundingClientRect()
        if (r && r.top <= y && r.bottom > y) found = SCENES[id]
      }
      if (location.hash.startsWith('#/')) found = READING
      if (found) change(found)
    }

    function draw(dt: number) {
      const k = still ? 1 : 1 - Math.exp(-dt * 2.6)
      const narrow = aspect < 0.9
      view.x += ((narrow ? scene.x * 0.25 : scene.x) - view.x) * k
      view.y += (scene.y - view.y) * k
      view.size += (scene.size * (narrow ? 1.25 : 1) - view.size) * k
      view.alpha += (scene.alpha * (narrow ? 0.6 : 1) - view.alpha) * k
      const m = 1 - Math.exp(-dt * 10)
      mouse.x += (mouse.tx - mouse.x) * m
      mouse.y += (mouse.ty - mouse.y) * m
      const tilt = Math.abs(mouse.tx) > 2 ? 0 : 1
      mouse.px += (mouse.x * 0.28 * tilt - mouse.px) * k
      mouse.py += (-mouse.y * 0.18 * tilt - mouse.py) * k
      const c = collapse < 0 ? 0 : collapse < 0.45 ? (collapse / 0.45) ** 3 : Math.max(0, 1 - (collapse - 0.45) / 0.35) ** 2
      gl!.uniform1f(loc.time, clock)
      gl!.uniform1f(loc.mix, mix)
      gl!.uniform1f(loc.size, view.size)
      gl!.uniform1f(loc.alpha, view.alpha)
      gl!.uniform1f(loc.collapse, c)
      gl!.uniform2f(loc.centre, view.x, view.y)
      gl!.uniform2f(loc.mouse, mouse.x, mouse.y)
      gl!.uniform2f(loc.tilt, mouse.px, mouse.py)
      gl!.uniform3f(loc.shock, shock.x, shock.y, shock.age)
      gl!.clear(gl!.COLOR_BUFFER_BIT)
      gl!.drawArrays(gl!.POINTS, 0, n)
    }

    let clock = Math.random() * 20
    let last = 0
    let age = 0
    let frame = 0
    let raf = 0
    const loop = (now: number) => {
      const dt = Math.min(0.05, (now - last) / 1000 || 0)
      last = now
      clock += dt
      mix = Math.min(1, mix + dt / TRAVEL)
      shock.age += dt
      if (collapse >= 0) {
        const before = collapse
        collapse += dt
        if (before < 0.45 && collapse >= 0.45) { shock.x = view.x; shock.y = view.y; shock.age = 0 }
        if (collapse > 0.85) collapse = -1
      }
      age += dt
      // the logo holds for a moment, unless the visitor is already on the way down
      if (frame++ % 10 === 0 && (age > INTRO_SECONDS || window.scrollY > 200)) pickScene()
      draw(dt)
      raf = requestAnimationFrame(loop)
    }

    const toClip = (e: PointerEvent) => [(e.clientX / window.innerWidth) * 2 - 1, 1 - (e.clientY / window.innerHeight) * 2] as const
    const onMove = (e: PointerEvent) => {
      if (e.pointerType === 'touch') return
      const [x, y] = toClip(e)
      if (mouse.tx > 2) { mouse.x = x; mouse.y = y }
      mouse.tx = x
      mouse.ty = y
    }
    const onLeave = () => { mouse.tx = mouse.ty = mouse.x = mouse.y = 9 }
    const onDown = (e: PointerEvent) => { [shock.x, shock.y] = toClip(e); shock.age = 0 }
    const onCollapse = () => { collapse = 0 }
    const onVisible = () => {
      cancelAnimationFrame(raf)
      last = performance.now()
      if (!document.hidden) raf = requestAnimationFrame(loop)
    }
    const onScrollStill = () => { pickScene(); draw(0) }

    resize()
    window.addEventListener('resize', resize)
    if (still) {
      window.addEventListener('scroll', onScrollStill, { passive: true })
      onScrollStill()
    } else {
      window.addEventListener('pointermove', onMove, { passive: true })
      window.addEventListener('pointerdown', onDown, { passive: true })
      document.documentElement.addEventListener('pointerleave', onLeave)
      window.addEventListener('cliq:collapse', onCollapse)
      document.addEventListener('visibilitychange', onVisible)
      raf = requestAnimationFrame(loop)
    }
    return () => {
      cancelAnimationFrame(raf)
      window.removeEventListener('resize', resize)
      window.removeEventListener('scroll', onScrollStill)
      window.removeEventListener('pointermove', onMove)
      window.removeEventListener('pointerdown', onDown)
      document.documentElement.removeEventListener('pointerleave', onLeave)
      window.removeEventListener('cliq:collapse', onCollapse)
      document.removeEventListener('visibilitychange', onVisible)
    }
  }, [still])

  // a new canvas when motion is switched, so the old GL state goes with the old one
  return <canvas key={String(still)} ref={canvas} aria-hidden className="pointer-events-none fixed inset-0 -z-10 h-full w-full" />
}
