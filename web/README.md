# CLIQ website

Vite 8, React 19, Tailwind 4, GSAP (ScrollTrigger, SplitText) and Lenis. Plan: `docs/website-plan.md`; design reference: `DESIGN.md`.

```bash
cd web
npm ci
npm run dev        # http://localhost:5173
npm run build      # gen-facts, tsc, vite build -> dist/
npm run lint
```

`npm run gen-facts` rewrites `src/data/facts.json` (version, benchmark numbers, test-case, chapter and
exercise counts) from the repo. Without the repo files around `web/` it keeps the committed file.
Do not type numbers into the sections by hand; read them from `facts`.

## Motion

- `src/components/QuantumField.tsx`: the WebGL particles behind the page. They take a shape per section
  (`SCENES`, keyed by the section's `id`; the shapes are in `src/lib/shapes.ts`) and move away from the pointer.
- `src/components/Cursor.tsx`: the light and ring around the pointer. `data-tilt` turns a card towards the
  pointer (it needs `relative`); `data-magnetic` pulls a button to it.
- `src/components/PageMotion.tsx`: entrances. `<Section>` headers get one by themselves; put `data-stagger` on a
  grid to bring its children in one by one.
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
