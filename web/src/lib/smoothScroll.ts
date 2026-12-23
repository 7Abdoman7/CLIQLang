import Lenis from 'lenis'
import { gsap } from 'gsap'
import { ScrollTrigger } from 'gsap/ScrollTrigger'
import { isStill } from '@/lib/motion'

gsap.registerPlugin(ScrollTrigger)

let current: Lenis | null = null
export const scrollToTop = () => jumpTo(null)

// The section a click is taking us to. The bar highlights it at once, and not each section on the way.
let target = ''
export const scrollTarget = () => target
const forget = () => { target = '' }

const inOut = (t: number) => (t < 0.5 ? 8 * t ** 4 : 1 - (-2 * t + 2) ** 4 / 2)

export const scrollToId = (id: string) => {
  if (id && window.location.hash.startsWith('#/')) {
    // the section is on the landing page and we are not: the hash change takes us there
    window.location.hash = id
    return
  }
  const el = document.getElementById(id)
  if (!el) return
  current?.resize() // the page may just have changed under Lenis
  if (current) {
    target = id
    window.dispatchEvent(new Event('cliq:going'))
    const screens = Math.abs(el.getBoundingClientRect().top) / window.innerHeight
    // further away takes longer, but nobody waits two seconds for a FAQ
    current.scrollTo(el, { duration: Math.min(1.8, 0.8 + screens * 0.12), easing: inOut, onComplete: forget })
  } else el.scrollIntoView({ behavior: 'auto' })
  history.replaceState(null, '', `#${id}`)
}

/** Puts the page at an element without travelling there. `gap` leaves room for the bar. */
export const jumpTo = (el: Element | null, gap = 0) => {
  current?.resize()
  const y = el ? Math.max(0, el.getBoundingClientRect().top + window.scrollY - gap) : 0
  if (current) current.scrollTo(y, { immediate: true, force: true })
  else window.scrollTo(0, y)
}
/** Travels to an element inside a page that is not the landing page. */
export const glideTo = (el: Element, gap = 0) => {
  if (current) current.scrollTo(el as HTMLElement, { offset: -gap, duration: 0.9, easing: inOut })
  else jumpTo(el, gap)
}

/** Holds the page still while a dialog is open. */
export const lockScroll = (on: boolean) => {
  if (on) current?.stop()
  else current?.start()
  document.documentElement.style.overflow = on ? 'hidden' : ''
}

/** Lenis drives scroll; GSAP ticker drives Lenis; ScrollTrigger follows Lenis. Off for reduced motion. */
export function initSmoothScroll(): () => void {
  if (isStill()) return () => {}
  const lenis = new Lenis({ autoRaf: false, syncTouch: false })
  current = lenis
  lenis.on('scroll', ScrollTrigger.update)
  const tick = (time: number) => lenis.raf(time * 1000)
  gsap.ticker.add(tick)
  gsap.ticker.lagSmoothing(0)
  // the visitor took the wheel
  window.addEventListener('wheel', forget, { passive: true })
  window.addEventListener('touchmove', forget, { passive: true })
  return () => {
    window.removeEventListener('wheel', forget)
    window.removeEventListener('touchmove', forget)
    forget()
    gsap.ticker.remove(tick)
    lenis.destroy()
    current = null
  }
}
