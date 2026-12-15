import { useEffect, useRef } from 'react'
import { gsap } from 'gsap'
import { ScrollTrigger } from 'gsap/ScrollTrigger'
import { useGSAP } from '@gsap/react'
import SplitText from '@/components/SplitText'
import { initSmoothScroll } from '@/lib/smoothScroll'

gsap.registerPlugin(ScrollTrigger, useGSAP)

export default function App() {
  const root = useRef<HTMLDivElement>(null)
  useEffect(() => initSmoothScroll(), [])

  useGSAP(
    () => {
      gsap.utils.toArray<HTMLElement>('.card').forEach((el) => {
        gsap.from(el, {
          opacity: 0, y: 80, duration: 0.8,
          scrollTrigger: { trigger: el, start: 'top 85%', toggleActions: 'play none none reverse' },
        })
      })
    },
    { scope: root },
  )

  return (
    <div ref={root}>
      <section className="flex h-screen items-center justify-center">
        <SplitText text="CLIQ" tag="h1" className="text-8xl font-bold text-sky-300" splitType="chars" trigger="load" />
      </section>
      {['Superposition', 'Entanglement', 'Measurement'].map((t) => (
        <section key={t} className="flex h-[70vh] items-center justify-center">
          <div className="card rounded-2xl border border-blue-500/40 bg-blue-950/30 px-12 py-16 text-3xl">{t}</div>
        </section>
      ))}
    </div>
  )
}
