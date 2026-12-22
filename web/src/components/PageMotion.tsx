import { useEffect } from 'react'
import { gsap } from 'gsap'
import { ScrollTrigger } from 'gsap/ScrollTrigger'
import { SplitText } from 'gsap/SplitText'
import { useStill } from '@/lib/motion'

gsap.registerPlugin(ScrollTrigger, SplitText)

/**
 * Entrances for the whole page, so a section gets them by using the shared parts:
 * `data-reveal` headers (from <Section>) rise word by word, and the children of `data-stagger`
 * elements arrive one after another.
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
          gsap.from(group.children, {
            y: 44, opacity: 0, scale: 0.97, duration: 0.9, ease: 'power3.out', stagger: 0.08, clearProps: 'transform,opacity,scale',
            scrollTrigger: { trigger: group, start: 'top 84%', once: true },
          })
        }
      })
    }
    // words are measured, so wait for the real font
    if (document.fonts) document.fonts.ready.then(start)
    else start()
    return () => { dead = true; ctx?.revert() }
  }, [still])
  return null
}
