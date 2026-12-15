import { load, lineOf } from './cliq.js';

const $ = (id) => document.getElementById(id);
const src = $('src'), hl = $('hl');
let cliq, errLine = null;

const GATES = new Set('H X Y Z S T SWAP Sdg Tdg SX SXdg ISWAP Rx Ry Rz Ph RPh P U1 U2 U3 U RXX RYY RZZ CX CNOT CY CZ CH CS CT CCX TOFFOLI CCZ CSWAP FREDKIN CRx CRy CRz CRX CRY CRZ CP CPHASE'.split(' '));
const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;');

function highlightLine(line) {
  const hash = line.indexOf('#');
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
  hl.innerHTML = src.value.split('\n')
    .map((l, i) => (i + 1 === errLine ? `<span class="e">${highlightLine(l) || ' '}</span>` : highlightLine(l)))
    .join('\n') + '\n';
  hl.scrollTop = src.scrollTop; hl.scrollLeft = src.scrollLeft;
}
src.addEventListener('scroll', () => { hl.scrollTop = src.scrollTop; hl.scrollLeft = src.scrollLeft; });

function showDiagnostics() {
  const { error, warnings } = cliq.diagnose(src.value);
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
  if (!error && !warnings.length) add('ok', 'No problems found.');
  paint();
  return !error;
}

function bars(rows) {
  return rows.map(({ label, p, extra }) =>
    `<div class="row"><span>|${label}⟩</span><span class="bar"><i style="width:${(p * 100).toFixed(2)}%"></i></span><span>${(p * 100).toFixed(1)}%<br><small>${extra}</small></span></div>`).join('');
}

const fmt = (x) => (Math.abs(x) < 5e-10 ? '0' : x.toFixed(4).replace(/\.?0+$/, ''));

function run() {
  const seed = Number($('seed').value) || 0, shots = Math.min(Number($('shots').value) || 0, 100000);
  const ok = showDiagnostics();
  const states = $('states'), shotsTab = $('shotsTab');
  if (ok) {
    const t0 = performance.now();
    const r = cliq.run(src.value, { seed, shots });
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
    const q = cliq.toQasm(src.value);
    $('qasm').textContent = q.qasm ?? `// ${q.error}`;
  } else {
    states.innerHTML = '<p class="note">Fix the error above to run the circuit.</p>';
  }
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
  const pick = (name) => { src.value = examples.find(([n]) => n === name)?.[1] ?? ''; run(); };
  sel.onchange = () => { location.hash = sel.value; pick(sel.value); };
  const start = decodeURIComponent(location.hash.slice(1));
  const first = examples.find(([n]) => n === start) ? start : (examples.find(([n]) => /bell/.test(n)) ?? examples[0])[0];
  sel.value = first; pick(first);
  let timer;
  src.addEventListener('input', () => { clearTimeout(timer); timer = setTimeout(showDiagnostics, 200); paint(); });
  src.addEventListener('keydown', (e) => { if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) { e.preventDefault(); run(); } });
  $('run').onclick = run;
})();
