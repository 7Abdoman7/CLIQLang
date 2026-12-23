import { createElement, Suspense, useEffect, useRef } from 'react'
import { initSmoothScroll } from '@/lib/smoothScroll'
import { pageFor } from '@/lib/pages'
import { pageOf, pathOf, useRoute } from '@/lib/route'
import { usePageSlide } from '@/lib/usePageSlide'
import { useStill } from '@/lib/motion'
import { Cursor } from '@/components/Cursor'
import { Nav } from '@/components/Nav'
import { PageMotion } from '@/components/PageMotion'
import { QuantumField } from '@/components/QuantumField'
import { Hero } from '@/sections/Hero'
import { CircuitDemo } from '@/sections/CircuitDemo'
import { Guide } from '@/sections/Guide'
import { Features } from '@/sections/Features'
import { Speed } from '@/sections/Speed'
import { Playground } from '@/sections/Playground'
import { Install } from '@/sections/Install'
import { Quotes } from '@/sections/Quotes'
import { About } from '@/sections/About'
import { Support } from '@/sections/Support'
import { Faq } from '@/sections/Faq'
import { FinalCta } from '@/sections/FinalCta'
import { Footer } from '@/sections/Footer'

export default function App() {
  const box = useRef<HTMLDivElement>(null)
  const route = usePageSlide(useRoute(), box)
  const page = pageOf(route)
  const still = useStill()
  useEffect(() => initSmoothScroll(), [still])
  return (
    <>
      <a href="#main" className="skip-link" onClick={(e) => { e.preventDefault(); document.getElementById('main')?.focus() }}>Skip to content</a>
      <QuantumField />
      <Cursor />
      <Nav />
      <div ref={box}>
        {page ? (
          <main id="main" tabIndex={-1}>
            <Suspense fallback={<p className="min-h-svh px-4 pt-24 text-center text-ink-subtle">Collapsing the wavefunction…</p>}>
              {createElement(pageFor(page), { path: pathOf(route) })}
            </Suspense>
          </main>
        ) : (
          <>
            <main id="main" tabIndex={-1}>
              <Hero />
              <CircuitDemo />
              <Guide />
              <Features />
              <Speed />
              <Playground />
              <Install />
              <Quotes />
              <About />
              <Support />
              <Faq />
            </main>
            <FinalCta />
          </>
        )}
        <Footer />
      </div>
      {!page && <PageMotion />}
    </>
  )
}
