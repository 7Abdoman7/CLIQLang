import { useEffect, useLayoutEffect, useRef, useState, type RefObject } from 'react'
import { gsap } from 'gsap'
import { isStill } from '@/lib/motion'
import { currentTab, keyOf, placeOf, tabOfHash } from '@/lib/nav'
import { preload } from '@/lib/pages'
import { pageOf } from '@/lib/route'
import { jumpTo } from '@/lib/smoothScroll'

/**
 * What slides. On the landing page these are the sections on screen and not their parent: one of them may be
 * pinned (`position: fixed`), and a transform on a parent would throw it off the screen.
 */
const partsOf = (page: HTMLElement) => {
  const sections = [...page.querySelectorAll('section[id]')].filter((s) => {
    const r = s.getBoundingClientRect()
    return r.bottom > 0 && r.top < window.innerHeight
  })
  return sections.length ? sections : [...page.querySelectorAll('main > *')]
}

/**
 * Moves between the landing page, the guide book and the walkthrough: the old page leaves, the new one arrives
 * from the side its tab is on. Returns the route to draw, which is the old one until the old page has left.
 */
export function usePageSlide(route: string, box: RefObject<HTMLDivElement | null>) {
  const [shown, setShown] = useState(route)
  const from = useRef(0)
  const leaving = pageOf(route) !== pageOf(shown)

  useEffect(() => {
    if (!leaving) return
    const page = box.current!
    const tab = tabOfHash(window.location.hash)
    const side = placeOf(tab ? keyOf(tab) : '') >= placeOf(currentTab.key) ? 1 : -1
    from.current = side
    let dead = false
    let left = false
    const swap = () => {
      if (dead) return
      left = true
      setShown(route)
    }
    if (isStill()) {
      void preload(pageOf(route)).then(swap)
      return () => { dead = true }
    }
    const parts = partsOf(page)
    gsap.killTweensOf([page, ...parts])
    const out = gsap.timeline()
      .to(parts, { x: -56 * side, duration: 0.28, ease: 'power2.in' }, 0)
      .to(page, { opacity: 0, duration: 0.26, ease: 'power1.in' }, 0)
    void Promise.all([out.then(), preload(pageOf(route))]).then(swap)
    return () => {
      dead = true
      out.kill()
      // changed their mind while the page was leaving: bring it back (a third choice overrides this)
      if (!left) gsap.to([page, ...parts], { x: 0, opacity: 1, duration: 0.3, clearProps: 'transform,opacity' })
    }
  }, [leaving, route, box])

  // the new page is in the document, still invisible: put it at the right place, then bring it in
  const page = pageOf(shown)
  const first = useRef(page)
  useLayoutEffect(() => {
    if (first.current === page) return
    first.current = page
    const el = box.current!
    let dead = false
    let tl: gsap.core.Timeline | undefined
    // two frames: the sections measure themselves (and the pinned one makes its room) in the first
    let frame = requestAnimationFrame(() => {
      frame = requestAnimationFrame(() => {
        if (dead) return
        if (!page) jumpTo(document.getElementById(window.location.hash.slice(1)))
        if (isStill()) { gsap.set(el, { clearProps: 'opacity' }); return }
        tl = gsap.timeline()
          .fromTo(partsOf(el), { x: 72 * from.current }, { x: 0, duration: 0.75, ease: 'expo.out', stagger: 0.05, clearProps: 'transform' }, 0)
          .to(el, { opacity: 1, duration: 0.45, ease: 'power1.out', clearProps: 'opacity' }, 0)
      })
    })
    return () => {
      dead = true
      cancelAnimationFrame(frame)
      tl?.progress(1)
    }
  }, [page, box])

  return leaving ? shown : route
}
