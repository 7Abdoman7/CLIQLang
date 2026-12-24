// Loads cliq.wasm and wraps its C-ABI functions. Works in browsers and in Node (ES module).

const enc = new TextEncoder();
const dec = new TextDecoder();

/** @param {string|URL|BufferSource|Response|Promise<Response>} source */
export async function load(source) {
  let instance;
  if (source instanceof ArrayBuffer || ArrayBuffer.isView(source)) {
    ({ instance } = await WebAssembly.instantiate(source, {}));
  } else {
    const res = await (typeof source === 'string' || source instanceof URL ? fetch(source) : source);
    if (WebAssembly.instantiateStreaming && res.headers?.get('content-type') === 'application/wasm') {
      ({ instance } = await WebAssembly.instantiateStreaming(res, {}));
    } else {
      ({ instance } = await WebAssembly.instantiate(await res.arrayBuffer(), {}));
    }
  }
  const x = instance.exports;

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

  const take = (ptr) => {
    const len = new DataView(x.memory.buffer).getUint32(ptr, true);
    const text = dec.decode(new Uint8Array(x.memory.buffer, ptr + 4, len));
    x.dealloc(ptr, 4 + len);
    return JSON.parse(text);
  };

  return {
    /** Runs once, then samples `shots` more runs. */
    run: (src, { seed = 1, shots = 0 } = {}) =>
      take(withText(src, (p, n) => x.run(p, n, seed >>> 0, shots >>> 0))),
    /** `{ error, warnings }` from CLIQ's own parser. */
    diagnose: (src) => take(withText(src, (p, n) => x.diagnose(p, n))),
    /** `{ qasm }` or `{ error }`. */
    toQasm: (src) => take(withText(src, (p, n) => x.to_qasm(p, n))),
    /** OpenQASM 2 or 3 as a CLIQ circuit: `{ cliq }` or `{ error }`. */
    fromQasm: (src) => take(withText(src, (p, n) => x.from_qasm(p, n))),
    /** Grades a guide-book exercise: `{ id, title, passed, message, hints }` or `{ error }`. */
    check: (src) => take(withText(src, (p, n) => x.check(p, n))),
    version: () => take(x.version()),
  };
}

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
