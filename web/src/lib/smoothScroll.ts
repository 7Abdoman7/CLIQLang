import Lenis from 'lenis'
import { gsap } from 'gsap'
import { ScrollTrigger } from 'gsap/ScrollTrigger'

gsap.registerPlugin(ScrollTrigger)

let current: Lenis | null = null
export const scrollToTop = () => {
  if (current) current.scrollTo(0, { immediate: true, force: true })
  else window.scrollTo(0, 0)
}
export const scrollToId = (id: string) => {
  const el = document.getElementById(id)
  if (!el) {
    // the section is on the landing page and we are not: the hash change takes us there
    if (id && window.location.hash.startsWith('#/')) window.location.hash = id
    return
  }
  current?.resize() // the page may just have changed under Lenis
  if (current) current.scrollTo(el, { duration: 1.2 })
  else el.scrollIntoView({ behavior: 'auto' })
  history.replaceState(null, '', `#${id}`)
}

/** Lenis drives scroll; GSAP ticker drives Lenis; ScrollTrigger follows Lenis. Off for reduced motion. */
export function initSmoothScroll(): () => void {
  if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) return () => {}
  const lenis = new Lenis({ autoRaf: false, syncTouch: false })
  current = lenis
  lenis.on('scroll', ScrollTrigger.update)
  const tick = (time: number) => lenis.raf(time * 1000)
  gsap.ticker.add(tick)
  gsap.ticker.lagSmoothing(0)
  return () => {
    gsap.ticker.remove(tick)
    lenis.destroy()
    current = null
  }
}
