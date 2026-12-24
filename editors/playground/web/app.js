import { load, lineOf, languageOf } from './cliq.js';
import { encodeShare, decodeShare } from './share.js';

const $ = (id) => document.getElementById(id);
const src = $('src'), hl = $('hl');
let cliq, errLine = null;
let ranWith = null; // what the results on screen were computed from; null before the first run

const DRAFT = 'cliq-playground', MINE = '(my circuit)';
const input = () => ({ code: src.value, seed: Number($('seed').value) || 0, shots: Math.min(Number($('shots').value) || 0, 100000) });
const fill = ({ code, seed, shots }) => { src.value = code; $('seed').value = seed; $('shots').value = shots; };
// Storage can be blocked or full: the playground then works without remembering.
function saveDraft() { try { localStorage.setItem(DRAFT, encodeShare(input())); } catch { /* not remembered */ } }
function readDraft() { try { return decodeShare(localStorage.getItem(DRAFT) ?? ''); } catch { return null; } }

function showStale() {
  const old = ranWith !== null && JSON.stringify(input()) !== ranWith;
  const el = $('stale');
  el.hidden = ranWith !== null && !old;
  // Written only when it changes, so a screen reader does not repeat it at every key
  const text = old ? 'You changed the circuit. These are the old results: press Run (Ctrl+Enter).' : 'Press Run (Ctrl+Enter) to see the results.';
  if (!el.hidden && el.textContent !== text) el.textContent = text;
  document.querySelector('.out').classList.toggle('old', old);
}

const GATES = new Set('H X Y Z S T SWAP Sdg Tdg SX SXdg ISWAP Rx Ry Rz Ph RPh P U1 U2 U3 U RXX RYY RZZ CX CNOT CY CZ CH CS CT CCX TOFFOLI CCZ CSWAP FREDKIN CRx CRy CRz CRX CRY CRZ CP CPHASE'.split(' '));
const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;');

function highlightLine(line, lang) {
  const hash = line.indexOf(lang === 'qasm' ? '//' : '#');
  const code = hash < 0 ? line : line.slice(0, hash);
  const comment = hash < 0 ? '' : line.slice(hash);
  let out = esc(code).replace(/^(\s*)([A-Za-z_]\w*)/, (m, ws, w) => {
    const l = w.toLowerCase();
    if (/^(if|while|for|with|macro|define|noise|matrix|oracle|measure|break|continue|end|endfor|endif|endwhile|endwith|endmacro)$/.test(l)) return `${ws}<span class="k">${w}</span>`;
    if (GATES.has(w)) return `${ws}<span class="g">${w}</span>`;
    return `${ws}<span class="u">${w}</span>`;
  });
  out = out.replace(/(?<![\w.])(\d+\.?\d*|\.\d+)\b|@\w*/g, (m) => `<span class="n">${m}</span>`);
  return out + (comment ? `<span class="c">${esc(comment)}</span>` : '');
}

function paint() {
  const lang = languageOf(src.value);
  hl.innerHTML = src.value.split('\n')
    .map((l, i) => (i + 1 === errLine ? `<span class="e">${highlightLine(l, lang) || ' '}</span>` : highlightLine(l, lang)))
    .join('\n') + '\n';
  hl.scrollTop = src.scrollTop; hl.scrollLeft = src.scrollLeft;
}
src.addEventListener('scroll', () => { hl.scrollTop = src.scrollTop; hl.scrollLeft = src.scrollLeft; });

const PYTHON = 'This is Python, and the playground runs circuits. In Qiskit, print the circuit with qasm3.dumps(circuit) (from qiskit import qasm3) and paste what it prints.';

// The circuit in CLIQ: what was typed, or what CLIQ reads from OpenQASM
function read(text) {
  const lang = languageOf(text);
  if (lang === 'cliq') return { lang, code: text, ...cliq.diagnose(text) };
  if (lang === 'python') return { lang, error: PYTHON, warnings: [] };
  const { cliq: code, error } = cliq.fromQasm(text);
  // CLIQ's own messages about the translation would name lines that are not in the editor
  return error ? { lang, error, warnings: [] } : { lang, code, error: cliq.diagnose(code).error?.replace(/ on line \d+/, '') ?? null, warnings: [] };
}

function showDiagnostics() {
  const circuit = read(src.value);
  const { error, warnings, lang } = circuit;
  errLine = error ? lineOf(error) : null;
  const ul = $('diags');
  ul.innerHTML = '';
  const add = (cls, text) => {
    const li = document.createElement('li');
    li.className = cls; li.textContent = text;
    const n = lineOf(text);
    if (n && cls !== 'ok') li.onclick = () => {
      const start = src.value.split('\n').slice(0, n - 1).join('\n').length + (n > 1 ? 1 : 0);
      src.focus(); src.setSelectionRange(start, start);
    };
    ul.append(li);
  };
  if (error) add('error', error);
  for (const w of warnings) add('warning', w);
  if (!error && !warnings.length) add('ok', lang === 'qasm' ? 'OpenQASM, no problems found.' : 'No problems found.');
  paint();
  return circuit;
}

function bars(rows) {
  return rows.map(({ label, p, extra }) =>
    `<div class="row"><span>|${label}⟩</span><span class="bar"><i style="width:${(p * 100).toFixed(2)}%"></i></span><span>${(p * 100).toFixed(1)}%<br><small>${extra}</small></span></div>`).join('');
}

const fmt = (x) => (Math.abs(x) < 5e-10 ? '0' : x.toFixed(4).replace(/\.?0+$/, ''));

function run() {
  const { seed, shots } = input();
  const { error, code, lang } = showDiagnostics();
  // OpenQASM came in, so the other language to show is CLIQ
  $('other').textContent = lang === 'qasm' ? 'CLIQ' : 'OpenQASM';
  const states = $('states'), shotsTab = $('shotsTab');
  if (!error) {
    const t0 = performance.now();
    const r = cliq.run(code, { seed, shots });
    const ms = performance.now() - t0;
    if (!r.ok) {
      states.innerHTML = `<p class="msg err">${esc(r.error)}</p>`; shotsTab.innerHTML = '';
    } else {
      const note = r.states_total > r.states.length ? ` (top ${r.states.length} of ${r.states_total})` : '';
      const measured = r.measured.length ? `<p class="note">Measured: ${r.measured.map(([q, v]) => `q${q} = ${v}`).join(', ')}</p>` : '';
      states.innerHTML = `<p class="note">${r.qubits} qubit${r.qubits === 1 ? '' : 's'}, one run with seed ${r.seed}${note} · ${ms.toFixed(1)} ms</p>${measured}` +
        bars(r.states.map((s) => ({ label: s.bits, p: s.p, extra: `${fmt(s.re)}${s.im < 0 ? '−' : '+'}${fmt(Math.abs(s.im))}i` })));
      const entries = Object.entries(r.counts).sort((a, b) => b[1] - a[1]);
      shotsTab.innerHTML = entries.length
        ? `<p class="note">${shots} shots, seed ${seed}</p>` + bars(entries.slice(0, 64).map(([bits, c]) => ({ label: bits, p: c / shots, extra: `${c}×` })))
        : '<p class="note">Set Shots above 0 to sample the circuit.</p>';
    }
    if (lang === 'qasm') $('qasm').textContent = code;
    else {
      const q = cliq.toQasm(code);
      $('qasm').textContent = q.qasm ?? `// ${q.error}`;
    }
  } else {
    states.innerHTML = '<p class="note">Fix the error above to run the circuit.</p>';
    shotsTab.innerHTML = states.innerHTML; $('qasm').textContent = '';
  }
  ranWith = JSON.stringify(input());
  showStale();
}

for (const b of document.querySelectorAll('.tabs button')) {
  b.onclick = () => {
    document.querySelectorAll('.tabs button').forEach((x) => x.classList.toggle('on', x === b));
    $('states').hidden = b.dataset.tab !== 'states';
    $('shotsTab').hidden = b.dataset.tab !== 'shots';
    $('qasm').hidden = b.dataset.tab !== 'qasm';
  };
}

(async () => {
  cliq = await load(new URL('./cliq.wasm', import.meta.url));
  $('version').textContent = `cliq ${cliq.version()}`;
  const examples = await (await fetch(new URL('./examples.json', import.meta.url))).json();
  const sel = $('example');
  for (const [name] of examples) sel.append(new Option(name, name));
  const mine = () => { if (sel.options[0]?.value !== MINE) sel.prepend(new Option(MINE, MINE)); sel.value = MINE; };
  // Someone's own circuit waits for Run: if it is one that hangs the tab, a reload must not run it again
  const open = (circuit) => { fill(circuit); mine(); ranWith = null; for (const id of ['states', 'shotsTab', 'qasm']) $(id).textContent = ''; showDiagnostics(); showStale(); };
  const pick = (name) => { sel.value = name; src.value = examples.find(([n]) => n === name)?.[1] ?? ''; run(); };
  const fromHash = () => {
    const shared = decodeShare(location.hash);
    if (shared) { open(shared); return true; }
    const name = location.hash.slice(1);
    if (examples.some(([n]) => n === name)) { pick(name); return true; }
    return false;
  };
  const clearHash = () => { if (location.hash) history.replaceState(null, '', location.pathname + location.search); };

  const draft = readDraft();
  if (draft) sel.prepend(new Option(MINE, MINE));
  if (!fromHash()) {
    if (draft) open(draft);
    else pick((examples.find(([n]) => /bell/.test(n)) ?? examples[0])[0]);
  }
  addEventListener('hashchange', fromHash);
  sel.onchange = () => {
    if (sel.value === MINE) { clearHash(); open(readDraft() ?? input()); return; }
    history.replaceState(null, '', `#${sel.value}`);
    pick(sel.value);
  };

  let timer;
  // From the first change it is the user's circuit: keep it, and drop the link to what it started from
  const edited = () => { saveDraft(); mine(); clearHash(); showStale(); };
  src.addEventListener('input', () => { clearTimeout(timer); timer = setTimeout(showDiagnostics, 200); paint(); edited(); });
  for (const id of ['seed', 'shots']) $(id).addEventListener('input', edited);
  src.addEventListener('keydown', (e) => { if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) { e.preventDefault(); run(); } });
  $('run').onclick = run;

  $('share').onclick = async () => {
    const hash = `#${encodeShare(input())}`;
    history.replaceState(null, '', hash);
    let label = 'Link copied';
    try { await navigator.clipboard.writeText(location.href); } catch { label = 'Copy it from the address bar'; }
    $('share').textContent = label;
    setTimeout(() => { $('share').textContent = 'Copy link'; }, 2500);
  };
})();
