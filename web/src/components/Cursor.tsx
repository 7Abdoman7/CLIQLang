import { useEffect, useRef } from 'react'
import { gsap } from 'gsap'
import { useStill } from '@/lib/motion'

/** The result of measuring a qubit, floating up from where you clicked. */
function measured(x: number, y: number) {
  const s = document.createElement('span')
  s.className = 'measured'
  s.setAttribute('aria-hidden', 'true')
  s.textContent = Math.random() < 0.5 ? '|0⟩' : '|1⟩'
  s.style.left = `${x}px`
  s.style.top = `${y}px`
  document.body.append(s)
  gsap.fromTo(s, { y: 0, opacity: 1, scale: 0.7 }, { y: -46, opacity: 0, scale: 1.15, duration: 0.95, ease: 'power2.out', onComplete: () => s.remove() })
}

/**
 * A glow and a ring that follow the pointer. The real cursor stays: this is decoration, not a replacement.
 * The ring wraps what can be clicked, `data-magnetic` elements lean towards the pointer, `data-tilt`
 * cards turn with it, and a click measures a qubit. On a touch screen only the last one is left, and the
 * particles follow the finger (QuantumField.tsx).
 */
export function Cursor() {
  const glow = useRef<HTMLDivElement>(null)
  const ring = useRef<HTMLDivElement>(null)
  const still = useStill()

  useEffect(() => {
    if (still) return
    if (!window.matchMedia('(hover: hover) and (pointer: fine)').matches) {
      // `click` and not `pointerdown`: that one also starts every scroll. A key press has no place (0, 0).
      const onTap = (e: MouseEvent) => { if (e.clientX || e.clientY) measured(e.clientX, e.clientY - 14) }
      window.addEventListener('click', onTap)
      return () => window.removeEventListener('click', onTap)
    }
    const g = glow.current!
    const r = ring.current!
    gsap.set([g, r], { xPercent: -50, yPercent: -50 })
    const gx = gsap.quickTo(g, 'x', { duration: 0.9, ease: 'power3' })
    const gy = gsap.quickTo(g, 'y', { duration: 0.9, ease: 'power3' })
    const rx = gsap.quickTo(r, 'x', { duration: 0.32, ease: 'power3' })
    const ry = gsap.quickTo(r, 'y', { duration: 0.32, ease: 'power3' })
    let seen = false
    let held: HTMLElement | null = null // magnetic element under the pointer
    let card: HTMLElement | null = null // tilting card under the pointer

    const release = (el: HTMLElement | null) => el && gsap.to(el, { x: 0, y: 0, duration: 0.7, ease: 'elastic.out(1, 0.45)', overwrite: 'auto' })
    const level = (el: HTMLElement | null) => el && gsap.to(el, { rotationX: 0, rotationY: 0, duration: 0.8, ease: 'power3.out', overwrite: 'auto' })

    const onMove = (e: PointerEvent) => {
      if (e.pointerType === 'touch') return
      if (!seen) {
        seen = true
        gsap.set([g, r], { x: e.clientX, y: e.clientY })
        gsap.to([g, r], { opacity: 1, duration: 0.4 })
      }
      gx(e.clientX); gy(e.clientY); rx(e.clientX); ry(e.clientY)
      const t = e.target instanceof Element ? e.target : null
      r.dataset.on = t?.closest('a, button, summary, [role="tab"], label') ? 'link' : t?.closest('pre, input, textarea') ? 'text' : ''

      const m = t?.closest<HTMLElement>('[data-magnetic]') ?? null
      if (m !== held) { release(held); held = m }
      if (m) {
        const b = m.getBoundingClientRect()
        gsap.to(m, { x: (e.clientX - b.left - b.width / 2) * 0.22, y: (e.clientY - b.top - b.height / 2) * 0.3, duration: 0.35, ease: 'power3.out', overwrite: 'auto' })
      }
      const c = t?.closest<HTMLElement>('[data-tilt]') ?? null
      if (c !== card) { level(card); card = c }
      if (c) {
        const b = c.getBoundingClientRect()
        const px = (e.clientX - b.left) / b.width
        const py = (e.clientY - b.top) / b.height
        c.style.setProperty('--mx', `${px * 100}%`)
        c.style.setProperty('--my', `${py * 100}%`)
        gsap.to(c, { rotationY: (px - 0.5) * 7, rotationX: (0.5 - py) * 7, transformPerspective: 900, duration: 0.5, ease: 'power3.out', overwrite: 'auto' })
      }
    }
    const onLeave = () => {
      seen = false
      gsap.to([g, r], { opacity: 0, duration: 0.3 })
      release(held); level(card)
      held = card = null
    }
    const onDown = (e: PointerEvent) => {
      if (e.pointerType === 'touch') return
      gsap.fromTo(r, { scale: 0.6 }, { scale: 1, duration: 0.5, ease: 'back.out(3)' })
      measured(e.clientX, e.clientY)
    }
    window.addEventListener('pointermove', onMove, { passive: true })
    window.addEventListener('pointerdown', onDown, { passive: true })
    document.documentElement.addEventListener('pointerleave', onLeave)
    return () => {
      window.removeEventListener('pointermove', onMove)
      window.removeEventListener('pointerdown', onDown)
      document.documentElement.removeEventListener('pointerleave', onLeave)
      gsap.set([g, r], { opacity: 0 })
      release(held); level(card)
    }
  }, [still])

  return (
    <div aria-hidden>
      <div ref={glow} className="cursor-glow" />
      <div ref={ring} className="cursor-ring" />
    </div>
  )
}
