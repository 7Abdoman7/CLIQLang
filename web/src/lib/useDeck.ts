import { useEffect, useRef, useState } from 'react'
import { useStill } from '@/lib/motion'

/**
 * A list with the class `deck` is a row to swipe through on phones and an ordinary grid elsewhere (index.css).
 * This turns the cards as they pass (`--d`: how many cards from the middle) and says which one is in the middle.
 */
export function useDeck<T extends HTMLElement>() {
  const ref = useRef<T>(null)
  const [at, setAt] = useState(0)
  const still = useStill()
  useEffect(() => {
    const box = ref.current!
    let frame = 0
    const read = () => {
      frame = 0
      const middle = box.scrollLeft + box.clientWidth / 2
      let best = 0
      let near = Infinity
      const cards = [...box.children] as HTMLElement[]
      cards.forEach((c, i) => {
        const d = (c.offsetLeft - box.offsetLeft + c.offsetWidth / 2 - middle) / c.offsetWidth
        if (Math.abs(d) < near) { near = Math.abs(d); best = i }
        const turn = still ? 0 : Math.max(-1.2, Math.min(1.2, d))
        c.style.setProperty('--d', turn.toFixed(3))
        c.style.setProperty('--far', Math.abs(turn).toFixed(3))
      })
      setAt(best)
    }
    const queue = () => { frame ||= requestAnimationFrame(read) }
    read()
    box.addEventListener('scroll', queue, { passive: true })
    window.addEventListener('resize', queue)
    return () => {
      cancelAnimationFrame(frame)
      box.removeEventListener('scroll', queue)
      window.removeEventListener('resize', queue)
    }
  }, [still])
  const go = (i: number) => {
    const box = ref.current!
    const c = box.children[i] as HTMLElement
    box.scrollTo({ left: c.offsetLeft - box.offsetLeft - (box.clientWidth - c.offsetWidth) / 2, behavior: still ? 'auto' : 'smooth' })
  }
  return { ref, at, go }
}
