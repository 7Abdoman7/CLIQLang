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

## Deploy

- **GitHub Pages**: `.github/workflows/pages.yml` builds the site and the WebAssembly playground and
  serves them at `/` and `/playground/`. Needs Settings, Pages, Source: GitHub Actions (once).
- **Vercel**: `web/vercel.json` configures the build. Import the repo in Vercel and pick the `web` project (Root Directory `web`; the repo-root `vercel.json` is for a root-directory import). Keep the
  Root Directory at the repo root; no environment variables are needed. `/playground` redirects to the
  Pages copy, because the playground needs the Rust toolchain to build.
