import { useEffect } from 'react'
import { gsap } from 'gsap'
import { ScrollTrigger } from 'gsap/ScrollTrigger'
import { SplitText } from 'gsap/SplitText'
import { useStill } from '@/lib/motion'

gsap.registerPlugin(ScrollTrigger, SplitText)

const PHONE = '(max-width: 767px)'

function pile(stack: HTMLElement) {
  const cards = [...stack.children] as HTMLElement[]
  let width = 0
  // one size for all, or a tall card would stick out from under a short one
  const measure = () => {
    if (stack.clientWidth === width) return
    width = stack.clientWidth
    stack.style.removeProperty('--tall')
    stack.style.setProperty('--tall', `${Math.max(...cards.map((c) => c.offsetHeight))}px`)
  }
  stack.dataset.stack = 'on'
  cards.forEach((c, i) => c.style.setProperty('--i', String(i)))
  measure()
  ScrollTrigger.addEventListener('refreshInit', measure)
  cards.slice(0, -1).forEach((card, i) => {
    gsap.to(card, {
      scale: 0.93, '--dim': 0.6, ease: 'none',
      scrollTrigger: { trigger: cards[i + 1], start: 'top 85%', end: `top ${88 + i * 7}px`, scrub: true },
    })
  })
  return () => {
    ScrollTrigger.removeEventListener('refreshInit', measure)
    stack.dataset.stack = ''
  }
}

/**
 * Entrances for the whole page, so a section gets them by using the shared parts:
 * `data-reveal` headers (from <Section>) rise word by word, and the children of `data-stagger`
 * elements arrive one after another. On phones a `data-stack` element is a pile instead: its cards stick
 * under the bar and the next one slides over them. A `.deck` is a row to swipe and comes in from the side.
 */
export function PageMotion() {
  const still = useStill()
  useEffect(() => {
    if (still) return
    let ctx: gsap.Context | undefined
    let dead = false
    const start = () => {
      if (dead) return
      ctx = gsap.context(() => {
        const phone = window.matchMedia(PHONE).matches
        // first: piles change the height of the page
        gsap.matchMedia().add(`${PHONE} and (min-height: 540px)`, () => {
          const undo = gsap.utils.toArray<HTMLElement>('[data-stack]').map(pile)
          return () => undo.forEach((u) => u())
        })
        for (const head of gsap.utils.toArray<HTMLElement>('[data-reveal]')) {
          const h2 = head.querySelector('h2')
          const rest = [...head.children].filter((c) => c !== h2)
          const tl = gsap.timeline({ scrollTrigger: { trigger: head, start: 'top 86%', once: true } })
          if (h2) {
            const split = SplitText.create(h2, { type: 'words', mask: 'words', aria: 'auto' })
            tl.from(split.words, { yPercent: 110, duration: 0.95, ease: 'expo.out', stagger: 0.045, onComplete: () => split.revert() })
          }
          tl.from(rest, { y: 18, opacity: 0, duration: 0.8, ease: 'power3.out', stagger: 0.1, clearProps: 'transform,opacity' }, h2 ? 0.12 : 0)
        }
        for (const group of gsap.utils.toArray<HTMLElement>('[data-stagger]')) {
          if (phone && group.dataset.stack === 'on') continue
          if (phone && group.matches('.deck')) {
            gsap.from(group, { x: 140, opacity: 0, duration: 1.1, ease: 'expo.out', clearProps: 'transform,opacity', scrollTrigger: { trigger: group, start: 'top 84%', once: true } })
            continue
          }
          gsap.from(group.children, {
            y: 44, opacity: 0, scale: 0.97, duration: 0.9, ease: 'power3.out', stagger: 0.08, clearProps: 'transform,opacity,scale',
            scrollTrigger: { trigger: group, start: 'top 84%', once: true },
          })
        }
        ScrollTrigger.refresh()
      })
    }
    // words are measured, so wait for the real font
    if (document.fonts) document.fonts.ready.then(start)
    else start()
    return () => { dead = true; ctx?.revert() }
  }, [still])
  return null
}
