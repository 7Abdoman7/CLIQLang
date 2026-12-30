'use strict';
// Pure helpers of the circuit builder panel (kept free of the vscode module so they can be tested).

/** Above this many qubits the panel does not run the circuit by itself after each change. */
const LIVE_QUBITS = 14;
const ROWS = 16;

/** The page of the panel. Everything it loads is a file of the extension: no inline script or style. */
function pageHtml({ csp, script, styles }) {
  return `<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src ${csp}; script-src ${csp};">
<meta name="viewport" content="width=device-width, initial-scale=1">
${styles.map((s) => `<link rel="stylesheet" href="${s}">`).join('\n')}
<title>CLIQ circuit</title>
</head>
<body>
<main id="builder"></main>
<section id="results" aria-label="Results"></section>
<script type="module" src="${script}"></script>
</body>
</html>`;
}

/** Whether the language server does not know the builder's requests (an older cliq). */
const tooOld = (err) => err?.code === -32601;

const TOO_OLD = 'CLIQ: this `cliq` is too old for the circuit builder. Install the latest version (https://cliqlang.org/#install) or point "cliq.server.path" at it, then run "CLIQ: Restart Language Server".';

/** The step the slider stands for in this diagram, or null for the whole circuit (as the builder does). */
function stepOf(at, diagram) {
  if (at === null || at === undefined) return null;
  const step = diagram.insert_at.filter((s) => s <= at).at(-1) ?? 0;
  return step >= diagram.steps ? null : step;
}

/** The seed of the panel's runs, so that a measurement does not jump between two edits. */
const SEED = 1;

/** The arguments of a run; a `--seed` in `cliq.run.extraArgs` wins. */
function runArgs(file, extra) {
  const own = extra.some((a) => a === '--seed' || a.startsWith('--seed='));
  return [file, '--json', ...(own ? [] : ['--seed', String(SEED)]), ...extra];
}

/** What the panel lists from the output of `cliq <file> --json`: the likeliest outcomes. */
function outcomes(run) {
  const likely = run.probabilities.map((p, i) => [i, p]).filter(([, p]) => p > 1e-9).sort((a, b) => b[1] - a[1] || a[0] - b[0]);
  return {
    qubits: run.qubits,
    total: likely.length,
    rows: likely.slice(0, ROWS).map(([i, p]) => ({ bits: i.toString(2).padStart(run.qubits, '0'), p })),
    measured: Object.entries(run.measured ?? {}).map(([q, v]) => `q${q} = ${v}`),
    order: run.bit_order === 'q0_leftmost' ? 'q0 is the leftmost bit' : 'q0 is the rightmost bit',
  };
}

module.exports = { LIVE_QUBITS, pageHtml, tooOld, TOO_OLD, stepOf, outcomes, runArgs };
