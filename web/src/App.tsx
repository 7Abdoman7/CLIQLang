import { lazy, Suspense, useEffect, useRef } from 'react'
import { initSmoothScroll, scrollToId } from '@/lib/smoothScroll'
import { useLearnRoute } from '@/book/route'
import { useStill } from '@/lib/motion'
import { Cursor } from '@/components/Cursor'
import { Nav } from '@/components/Nav'
import { PageMotion } from '@/components/PageMotion'
import { QuantumField } from '@/components/QuantumField'
import { Hero } from '@/sections/Hero'
import { CircuitDemo } from '@/sections/CircuitDemo'
import { Features } from '@/sections/Features'
import { Speed } from '@/sections/Speed'
import { Playground } from '@/sections/Playground'
import { Install } from '@/sections/Install'
import { Quotes } from '@/sections/Quotes'
import { About } from '@/sections/About'
import { Faq } from '@/sections/Faq'
import { FinalCta } from '@/sections/FinalCta'
import { Footer } from '@/sections/Footer'

const Book = lazy(() => import('@/book/Book'))

export default function App() {
  const learn = useLearnRoute()
  const learning = learn !== null
  const wasLearning = useRef(learning)
  const still = useStill()
  useEffect(() => initSmoothScroll(), [still])
  // Leaving the book for a section (`#speed`): the section only exists once the landing page is back.
  useEffect(() => {
    if (wasLearning.current && !learning) {
      // next frame, after the sections have measured themselves
      requestAnimationFrame(() => requestAnimationFrame(() => scrollToId(window.location.hash.slice(1))))
    }
    wasLearning.current = learning
  }, [learning])
  return (
    <>
      <a href="#main" className="skip-link" onClick={(e) => { e.preventDefault(); document.getElementById('main')?.focus() }}>Skip to content</a>
      <QuantumField />
      <Cursor />
      <Nav />
      {learning ? (
        <main id="main" tabIndex={-1}>
          <Suspense fallback={<p className="min-h-svh px-4 pt-24 text-center text-ink-subtle">Collapsing the wavefunction…</p>}>
            <Book path={learn} />
          </Suspense>
        </main>
      ) : (
        <>
          <main id="main" tabIndex={-1}>
            <Hero />
            <CircuitDemo />
            <Features />
            <Speed />
            <Playground />
            <Install />
            <Quotes />
            <About />
            <Faq />
          </main>
          <FinalCta />
        </>
      )}
      <Footer />
      {!learning && <PageMotion />}
    </>
  )
}
