import { useEffect } from 'react'
import { initSmoothScroll } from '@/lib/smoothScroll'
import { Nav } from '@/components/Nav'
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

export default function App() {
  useEffect(() => initSmoothScroll(), [])
  return (
    <>
      <a href="#main" className="skip-link">Skip to content</a>
      <Nav />
      <main id="main">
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
      <Footer />
    </>
  )
}
