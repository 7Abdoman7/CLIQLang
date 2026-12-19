export const REPO = 'https://github.com/7Abdoman7/CLIQLang'
export const LINKS = {
  repo: REPO,
  releases: `${REPO}/releases`,
  changelog: `${REPO}/blob/main/CHANGELOG.md`,
  walkthrough: `${REPO}/blob/main/docs/WALKTHROUGH.md`,
  book: `${REPO}/blob/main/book/README.md`,
  benchmarks: `${REPO}/blob/main/benchmarks/RESULTS.md`,
  issues: `${REPO}/issues`,
  pypi: 'https://pypi.org/project/cliq-lang/',
  vscode: 'https://marketplace.visualstudio.com/items?itemName=7Abdoman7.cliq-lang',
  doi: 'https://doi.org/10.5281/zenodo.25117347',
  // The playground is built by the GitHub Pages workflow (it needs the Rust toolchain). On Pages it is the
  // sibling folder; on Vercel it is set to the Pages URL through VITE_PLAYGROUND_URL.
  playground: (import.meta.env.VITE_PLAYGROUND_URL as string | undefined) ?? './playground/',
}
