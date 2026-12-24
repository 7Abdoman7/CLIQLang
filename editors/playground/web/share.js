// A circuit in a link: #code=<base64url of the UTF-8 JSON {code, seed, shots}>. The part after # stays in the
// browser, so no server sees the circuit.
const PREFIX = 'code=';

export function encodeShare({ code, seed, shots }) {
  const bytes = new TextEncoder().encode(JSON.stringify({ code, seed, shots }));
  let bin = '';
  for (const b of bytes) bin += String.fromCharCode(b);
  return PREFIX + btoa(bin).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}

// Returns null for anything that is not a complete share link: anyone can write one.
export function decodeShare(hash) {
  const h = hash.replace(/^#/, '');
  if (!h.startsWith(PREFIX)) return null;
  try {
    const bin = atob(h.slice(PREFIX.length).replace(/-/g, '+').replace(/_/g, '/'));
    const bytes = Uint8Array.from(bin, (c) => c.charCodeAt(0));
    const v = JSON.parse(new TextDecoder('utf-8', { fatal: true }).decode(bytes));
    return typeof v?.code === 'string' ? { code: v.code, seed: count(v.seed, 1), shots: count(v.shots, 1000) } : null;
  } catch {
    return null;
  }
}

const count = (x, fallback) => (Number.isSafeInteger(x) && x >= 0 ? x : fallback);
