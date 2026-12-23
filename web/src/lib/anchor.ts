/** The id GitHub gives a heading, so that links into WALKTHROUGH.md work here too (as in scripts/gen-walkthrough.mjs). */
export const anchorOf = (heading: string) =>
  heading.toLowerCase().replace(/[^\p{L}\p{N}\s_-]/gu, '').trim().replace(/\s/g, '-')
