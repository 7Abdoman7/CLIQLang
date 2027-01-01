// Loads cliq.wasm and wraps its C-ABI functions. Works in browsers and in Node (ES module).

const enc = new TextEncoder();
const dec = new TextDecoder();

/** @param {string|URL|BufferSource|Response|Promise<Response>} source */
export async function load(source) {
  let instance, module;
  if (source instanceof ArrayBuffer || ArrayBuffer.isView(source)) {
    ({ instance, module } = await WebAssembly.instantiate(source, {}));
  } else {
    const res = await (typeof source === 'string' || source instanceof URL ? fetch(source) : source);
    if (WebAssembly.instantiateStreaming && res.headers?.get('content-type') === 'application/wasm') {
      ({ instance, module } = await WebAssembly.instantiateStreaming(res, {}));
    } else {
      ({ instance, module } = await WebAssembly.instantiate(await res.arrayBuffer(), {}));
    }
  }
  let x = instance.exports;

  const withText = (text, fn) => {
    const bytes = enc.encode(text);
    const ptr = x.alloc(bytes.length);
    new Uint8Array(x.memory.buffer, ptr, bytes.length).set(bytes);
    try {
      return fn(ptr, bytes.length);
    } finally {
      x.dealloc(ptr, Math.max(bytes.length, 1));
    }
  };

  // several texts at once, as (ptr, len) pairs
  const withTexts = (texts, fn, args = []) => (texts.length
    ? withText(texts[0], (p, n) => withTexts(texts.slice(1), fn, [...args, p, n]))
    : fn(...args));

  const take = (ptr) => {
    const len = new DataView(x.memory.buffer).getUint32(ptr, true);
    const text = dec.decode(new Uint8Array(x.memory.buffer, ptr + 4, len));
    x.dealloc(ptr, 4 + len);
    return JSON.parse(text);
  };

  // A trap (out of memory, a bug in Rust) leaves the instance's memory half-written: start a
  // fresh one, so the next circuit is not answered by the wreck of this one.
  const safely = (call) => {
    try {
      return call();
    } catch {
      x = new WebAssembly.Instance(module, {}).exports;
      return { ok: false, line: null, error: 'CLIQ could not handle this circuit in the browser (too big, or a bug): try the cliq command on your computer.', warnings: [] };
    }
  };

  const api = {
    /** Runs once, then samples `shots` more runs. */
    run: (src, { seed = 1, shots = 0, minimize = 'swaps' } = {}) =>
      take(withText(src, (p, n) => x.run(p, n, seed >>> 0, shots >>> 0, minimize === 'depth' ? 1 : 0))),
    /** What the noise does (`cliq noise --json`), or `{ error }`. */
    noiseReport: (src, { seed = 1, minimize = 'swaps' } = {}) =>
      take(withText(src, (p, n) => x.noise_report(p, n, seed >>> 0, minimize === 'depth' ? 1 : 0))),
    /** A value with noise taken back out (`cliq --expect OBS --mitigate HOW`), or `{ error }`. `method` is 'readout', 'zne' or 'readout,zne'. */
    mitigate: (src, observable, { method = 'readout,zne', seed = 1, minimize = 'swaps' } = {}) =>
      take(withTexts([src, observable], (...a) => x.mitigate(...a, { readout: 1, zne: 2 }[method] ?? 3, seed >>> 0, minimize === 'depth' ? 1 : 0))),
    /** `{ error, warnings }` from CLIQ's own parser. */
    diagnose: (src) => take(withText(src, (p, n) => x.diagnose(p, n))),
    /** `{ qasm }` or `{ error }`. */
    toQasm: (src) => take(withText(src, (p, n) => x.to_qasm(p, n))),
    /** OpenQASM 2 or 3 as a CLIQ circuit: `{ cliq }` or `{ error }`. */
    fromQasm: (src) => take(withText(src, (p, n) => x.from_qasm(p, n))),
    /** Grades a guide-book exercise: `{ id, title, passed, message, hints }` or `{ error }`. */
    check: (src) => take(withText(src, (p, n) => x.check(p, n))),
    /** CLIQ's placing and routing on the chip (`cliq map --json`), or `{ error }`. `chip` and `map` override the file. */
    mapping: (src, { chip = '', map = '', minimize = 'swaps', compare = false } = {}) =>
      take(withTexts([src, chip, map], (...a) => x.mapping(...a, minimize === 'depth' ? 1 : 0, compare ? 1 : 0))),
    /** How many qubits the circuit has, without running it: `{ qubits }` or `{ error }`. */
    qubits: (src) => take(withText(src, (p, n) => x.qubits(p, n))),
    /** `[[name or pattern, description], ...]`: the chip shapes and bundled chips. */
    chips: () => take(x.chips()),
    /** The circuit as the builder draws it (ADR-071): `{ok, columns, ...}` or `{ok:false, error, line}`. */
    diagram: (src) => take(withText(src, (p, n) => x.diagram(p, n))),
    /** One diagram edit: `{ok, text, edit, line, message}` or `{ok:false, error}`. */
    diagramEdit: (src, edit) => take(withTexts([src, JSON.stringify(edit)], x.diagram_edit)),
    /** The text that runs only the first `steps` diagram steps: `{ok, text}` or `{ok:false, error}`. */
    diagramPrefix: (src, steps) => take(withText(src, (p, n) => x.diagram_prefix(p, n, steps))),
    /** The gates the builder offers. */
    palette: () => take(x.diagram_palette()),
    version: () => take(x.version()),
  };
  return Object.fromEntries(Object.entries(api).map(([name, fn]) => [name, (...a) => safely(() => fn(...a))]));
}

// only lines CLIQ reads as settings: `NOISE ... =`, `NOISE FROM` or a block
const NOISY = /^[ \t]*noise\b[^#\n]*(=|\{|\bfrom\b)/im;
/** Whether the circuit asks for noise, so that there is a noise report to show. */
export const hasNoise = (src) => NOISY.test(src);

/** The 1-based line number in a parser message, or null. */
export function lineOf(message) {
  const m = /line (\d+)/.exec(message || '');
  return m ? Number(m[1]) : null;
}

/** What someone pasted: 'cliq', 'qasm', or 'python' (which cannot run here, so it is worth naming). */
export function languageOf(src) {
  const code = src.replace(/\/\*[\s\S]*?\*\/|\/\/.*/g, '');
  if (/^\s*(OPENQASM\b|include\s*"|(qreg|creg)\s+\w+\s*\[|(qubit|bit)(\s*\[\s*\d+\s*\])?\s+\w+\s*;)/m.test(code)) return 'qasm';
  if (/^\s*(from\s+[\w.]+\s+import\b|import\s+\w+)|\bQuantumCircuit\s*\(/m.test(src)) return 'python';
  return 'cliq';
}

// ---- CHIP and MAP lines, and the chip picture ----
// The circuit is only edited here; what it means (which chip, where each qubit sits, the SWAPs) is CLIQ's answer.

// `CHIP ...` and `MAP ...` (capitals, as CLIQ reads them) are statements; `MAP [0]` is somebody's own gate
const statement = (word) => new RegExp(`^(\\s*)${word}(?=\\s+[^\\s\\[(#])`);

const findLine = (lines, word) => lines.findIndex((l) => statement(word).test(l));

/** What the file's CHIP line says ("line 4"), or null. */
export function chipOf(src) {
  const lines = src.split('\n');
  const i = findLine(lines, 'CHIP');
  return i < 0 ? null : lines[i].replace(statement('CHIP'), '').split('#')[0].trim();
}

/** Whether a CHIP line's words name a chip file, which a browser cannot open. */
export const isChipFile = (spec) => /^file\s+\S/i.test(spec ?? '');
export const NO_CHIP_FILES = 'Chip files are not read in the browser: write the pairs as CHIP links 0-1, 1-2, or run cliq on your computer.';

export const hasMap = (src) => findLine(src.split('\n'), 'MAP') >= 0;

// only lines CLIQ reads as settings: one without `=` is skipped with a warning
const SWAP_NOISE = /^[ \t]*NOISE[ \t]+(SWAP|LINK)\b[^#\n]*=/i;
// the same inside a `NOISE { ... }` block, where the word NOISE is left out
const SWAP_ENTRY = /^[ \t]*(SWAP|LINK)\b[^#\n]*=/i;

/** Which lines put noise on the routing SWAPs. */
function swapNoiseLines(src) {
  let block = false;
  return src.split('\n').map((line) => {
    const code = line.split('#')[0].trim();
    if (block) {
      if (code === '}') block = false;
      return SWAP_ENTRY.test(line);
    }
    if (/^NOISE\s*\{$/i.test(code)) block = true;
    return SWAP_NOISE.test(line);
  });
}

/** Whether the chip changes the results: the file puts noise on the routing SWAPs. */
export const hasSwapNoise = (src) => swapNoiseLines(src).includes(true);
export const withoutSwapNoise = (src) => {
  const swap = swapNoiseLines(src);
  return src.split('\n').map((l, i) => (swap[i] ? '' : l)).join('\n');
};

// Replaces one line, keeping its indent and its trailing comment
function rewrite(line, text) {
  const indent = /^\s*/.exec(line)[0];
  const hash = line.indexOf('#');
  return indent + text + (hash < 0 ? '' : `${/\s*$/.exec(line.slice(0, hash))[0] || ' '}${line.slice(hash)}`);
}

/** The circuit with its MAP line replaced by `text` (added after CHIP if there is none); null removes it. Nothing else changes. */
export function setMapLine(src, text) {
  const lines = src.split('\n');
  const i = findLine(lines, 'MAP');
  if (text === null) return i < 0 ? src : lines.filter((l) => !statement('MAP').test(l)).join('\n');
  if (i >= 0) lines[i] = rewrite(lines[i], text);
  else {
    const chip = findLine(lines, 'CHIP');
    // Without a CHIP line, before the first statement
    const first = lines.findIndex((l) => !/^\s*(#|$)/.test(l));
    lines.splice(chip >= 0 ? chip + 1 : Math.max(first, 0), 0, text);
  }
  return lines.join('\n');
}

/** The circuit with the chip `spec`; null takes CHIP and MAP out (MAP means nothing without a chip). */
export function setChipLine(src, spec) {
  const lines = src.split('\n');
  const i = findLine(lines, 'CHIP');
  if (spec === null) return lines.filter((l) => !statement('CHIP').test(l) && !statement('MAP').test(l)).join('\n');
  if (i >= 0) lines[i] = rewrite(lines[i], `CHIP ${spec}`);
  else {
    const first = lines.findIndex((l) => !/^\s*(#|$)/.test(l));
    lines.splice(first < 0 ? lines.length : first, 0, `CHIP ${spec}`);
  }
  return lines.join('\n');
}

/** The mapping after moving what sits on chip qubit `from` to `to`; a qubit already there takes `from`. */
export function moveQubit(mapping, from, to) {
  return mapping.map((at) => (at === from ? to : at === to ? from : at));
}

/** The mapping as the `map` argument of `mapping()`. */
export const mapArg = (mapping) => mapping.map((at, q) => `${q}->${at}`).join(', ');

/** The chip qubit nearest to `at` in the direction of an arrow key, or `at` when there is none. */
export function neighbourInDirection(positions, at, key) {
  const [dx, dy] = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[key];
  let best = at, score = Infinity;
  positions.forEach(([x, y], i) => {
    const along = (x - positions[at][0]) * dx + (y - positions[at][1]) * dy;
    const across = Math.abs((x - positions[at][0]) * dy) + Math.abs((y - positions[at][1]) * dx);
    // ahead of us, preferring what is straight ahead
    if (i !== at && along > 1e-9 && along + 2 * across < score) { best = i; score = along + 2 * across; }
  });
  return best;
}

/** The smallest distance between two chip qubits of the drawing (1 when there is only one). */
export function closest(positions) {
  let min = Infinity;
  for (let i = 0; i < positions.length; i++) {
    for (let j = i + 1; j < positions.length; j++) {
      const d = Math.hypot(positions[i][0] - positions[j][0], positions[i][1] - positions[j][1]);
      if (d > 1e-9 && d < min) min = d;
    }
  }
  return Number.isFinite(min) ? min : 1;
}

/** Chip shapes to offer for a circuit of `n` qubits. */
export function shapesFor(n) {
  const two = Math.max(n, 2);
  const cols = Math.ceil(Math.sqrt(two));
  return [`line ${two}`, `ring ${Math.max(n, 3)}`, `grid ${Math.ceil(two / cols)}x${cols}`, `star ${two}`, `full ${two}`];
}

/** Where the number of a link's SWAPs goes: off the middle, so that crossing links do not share a place. */
export const labelAt = ([x1, y1], [x2, y2]) => [x1 + (x2 - x1) * 0.42, y1 + (y2 - y1) * 0.42];

/** The links that carry SWAPs, the busiest first: `[[a, b, swaps], ...]`. */
export function busyLinks(links, linkSwaps) {
  return links.map(([a, b], i) => [a, b, linkSwaps[i]]).filter(([, , n]) => n > 0).sort((p, q) => q[2] - p[2]);
}

/** What a step of the mapping is, in words. UNDO and MEASURE steps are SWAPs CLIQ adds, not gates of the circuit. */
export function stepText({ gate, qubits }, names) {
  const who = qubits.map((q) => names[q]).join(', ');
  if (gate === 'UNDO') return 'putting qubits back after a block';
  if (gate === 'MEASURE') return `measuring ${who} where it started`;
  return `${gate} on ${who}`;
}
