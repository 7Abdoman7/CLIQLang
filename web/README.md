# CLIQ website

Vite 8, React 19, Tailwind 4, GSAP (ScrollTrigger, SplitText) and Lenis. Plan: `docs/website-plan.md`; design reference: `DESIGN.md`.

```bash
cd web
npm ci
npm run dev        # http://localhost:5173
npm run build      # gen-*, tsc, vite build -> dist/
npm run lint
```

`npm run gen-facts` rewrites `src/data/facts.json` (version, benchmark numbers, test-case, chapter and
exercise counts) from the repo. Without the repo files around `web/` it keeps the committed file.
Do not type numbers into the sections by hand; read them from `facts`.

`npm run build` also regenerates `src/book/book.json` and `outline.json` from `book/`, and
`src/walkthrough/walkthrough.json` from `docs/WALKTHROUGH.md`. Commit them.

## Colour: 60-30-10

About 60% canvas, 30% charcoal surfaces (`.panel`, bars, code), 10% blue and cyan. Most of the 10% is in the two
`.accent-panel` blocks (the guide book and the last call to action), so don't add a third without taking
something away. The tokens are in `src/index.css`.

## Motion

- `src/lib/usePageSlide.ts`: the move between the landing page, the guide book and the walkthrough. The page
  slides in from the side its tab is on. `src/lib/pages.ts` loads a page when the pointer reaches its tab.

- `src/components/QuantumField.tsx`: the WebGL particles behind the page. They take a shape per section
  (`SCENES`, keyed by the section's `id`; the shapes are in `src/lib/shapes.ts`) and move away from the pointer.
- `src/components/Cursor.tsx`: the light and ring around the pointer. `data-tilt` turns a card towards the
  pointer (it needs `relative`); `data-magnetic` pulls a button to it.
- `src/components/PageMotion.tsx`: entrances. `<Section>` headers get one by themselves; put `data-stagger` on a
  grid to bring its children in one by one.
- Phones (under 768px) get the same show from scrolling, swiping and touch:
  - `<Stage>` (`Section.tsx`) is room above a heading where the particles draw the section's shape. The shape scrolls
    with it, then spreads out dimly behind the text. The particles also follow the finger, the speed of the scroll and,
    on Android, the tilt of the phone; a phone that can't keep up draws fewer pixels.
  - The demo holds still with `position: sticky` while you scroll through it (a script that pins lags behind a finger).
  - `data-stack` makes a grid a pile of cards that slide over each other, `.deck` (`src/lib/useDeck.ts`) a row to
    swipe. Both are ordinary grids from 768px up. `PhoneArt.tsx` has the pictures on the feature cards.
  - Anything that waits beside the screen must be inside `main`, which clips it; otherwise the phone zooms out.
- `src/lib/nav.ts`: the links in the bar, the phone menu and the Ctrl+K palette.
- All of it stops for `prefers-reduced-motion` and for the "Pause motion" button (`src/lib/motion.ts`).

## Deploy

- **GitHub Pages**: `.github/workflows/pages.yml` builds the site and the WebAssembly playground and
  serves them at <https://cliqlang.org/> and `/playground/`. Needs Settings, Pages, Source: GitHub Actions (once).
  The domain is set there too (Custom domain), not in a `CNAME` file, which a workflow deploy ignores. Its DNS is at
  Cloudflare: GitHub's four `A` and four `AAAA` records on `cliqlang.org` and a `CNAME` from `www` to
  `7abdoman7.github.io`, all "DNS only". The old github.io address redirects to it.
- **Vercel**: `web/vercel.json` configures the build. Import the repo in Vercel and set Root Directory
  to `web` (the repo-root `vercel.json` is for an import that keeps the repo root instead); no
  environment variables are needed. `/playground` redirects to the
  Pages copy, because the playground needs the Rust toolchain to build.
