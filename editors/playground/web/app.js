import { load, lineOf, languageOf, chipOf, hasMap, setMapLine, setChipLine, moveQubit, mapArg, neighbourInDirection, closest, shapesFor, stepText, labelAt, busyLinks, hasSwapNoise, withoutSwapNoise, isChipFile, NO_CHIP_FILES, hasNoise } from './cliq.js';
import { encodeShare, decodeShare } from './share.js';
import { createBuilder } from './builder.js';

const $ = (id) => document.getElementById(id);
const src = $('src'), hl = $('hl');
let cliq, errLine = null;
let builder = null, selLine = null; // the circuit builder, and the line of its selected gate
let stepAt = null;                  // the builder's slider: run only this many steps (null: all)
// A diagram edit runs the circuit by itself up to this size; bigger ones wait for Run
const LIVE_QUBITS = 16;
let ranWith = null; // what the results on screen were computed from; null before the first run

const DRAFT = 'cliq-playground', MINE = '(my circuit)';
const input = () => ({ code: src.value, seed: Number($('seed').value) || 0, shots: Math.min(Number($('shots').value) || 0, 100000) });
const fill = ({ code, seed, shots }) => { src.value = code; $('seed').value = seed; $('shots').value = shots; };
// Storage can be blocked or full: the playground then works without remembering.
function saveDraft() { try { localStorage.setItem(DRAFT, encodeShare(input())); } catch { /* not remembered */ } }
function readDraft() { try { return decodeShare(localStorage.getItem(DRAFT) ?? ''); } catch { return null; } }

// What the results depend on: under SWAP noise the router's choice too
const depends = () => JSON.stringify([input(), hasSwapNoise(src.value) ? minimize() : null]);

function showStale() {
  const old = ranWith !== null && depends() !== ranWith;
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
    if (/^(if|while|for|with|macro|define|noise|matrix|oracle|measure|break|continue|end|endfor|endif|endwhile|endwith|endmacro)$/.test(l) || (/^(CHIP|MAP)$/.test(w) && /^\s*\w+\s+[^\s[(]/.test(code))) return `${ws}<span class="k">${w}</span>`;
    if (GATES.has(w)) return `${ws}<span class="g">${w}</span>`;
    return `${ws}<span class="u">${w}</span>`;
  });
  out = out.replace(/(?<![\w.])(\d+\.?\d*|\.\d+)\b|@\w*/g, (m) => `<span class="n">${m}</span>`);
  return out + (comment ? `<span class="c">${esc(comment)}</span>` : '');
}

function paint() {
  const lang = languageOf(src.value);
  hl.innerHTML = src.value.split('\n')
    .map((l, i) => {
      const mark = i + 1 === errLine ? 'e' : i + 1 === selLine ? 's' : '';
      return mark ? `<span class="${mark}">${highlightLine(l, lang) || ' '}</span>` : highlightLine(l, lang);
    })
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
  showChip(circuit);
  return circuit;
}

// ---- the chip picture ----
let chipMap = null;     // CLIQ's answer for the circuit in the editor, or null
let picked = null;      // the chip qubit whose circuit qubit is picked up
let at = 0;             // the one place of the board that Tab reaches
let drag = null, dragged = false;
let chipNames = [];     // the bundled chips
const minimize = () => document.querySelector('input[name=minimize]:checked').value; // what the router keeps small

const make = (tag, props = {}, ...children) => {
  const el = Object.assign(document.createElement(tag), props);
  el.append(...children);
  return el;
};

// The shapes on offer fit the circuit; the CHIP line's own words stay selectable
function showShapes(spec, qubits) {
  const sel = $('chipShape');
  const list = [...shapesFor(qubits), ...chipNames];
  if (spec && !list.includes(spec)) list.unshift(spec);
  if (sel.dataset.list !== JSON.stringify(list)) {
    sel.replaceChildren(new Option('none', ''), ...list.map((s) => new Option(s, s)));
    sel.dataset.list = JSON.stringify(list);
  }
  sel.value = spec ?? '';
}

function showChip({ lang, code }) {
  const spec = lang === 'cliq' ? chipOf(src.value) : null;
  chipMap = null;
  let answer = null;
  if (spec !== null) {
    answer = isChipFile(spec) ? { error: NO_CHIP_FILES } : cliq.mapping(code, { minimize: minimize() });
    if (!answer.error) chipMap = answer;
  }
  let qubits = chipMap?.mapping.length ?? 0;
  if (!qubits && lang === 'cliq') {
    // how many qubits the shapes must hold (parses, does not run)
    // (without the chip: one too small must not stop a bigger one being offered)
    qubits = cliq.qubits(setChipLine(withoutSwapNoise(code), null)).qubits ?? 0;
  }
  $('chipShape').disabled = lang !== 'cliq';
  $('chipShape').parentElement.title = lang === 'cliq' ? '' : 'Chips are picked for CLIQ circuits: this one is OpenQASM or Python';
  showShapes(spec, qubits);

  $('chip').hidden = spec === null;
  if (spec === null) { picked = null; return; }
  $('chipTitle').textContent = chipMap ? `Chip: ${chipMap.chip} (${chipMap.chip_qubits} qubits)` : `Chip: ${spec}`;
  $('chipError').hidden = !answer.error;
  $('chipError').textContent = answer.error ?? '';
  $('chipBody').hidden = !chipMap;
  $('chipAuto').disabled = !hasMap(src.value);
  if (!chipMap) { picked = null; return; }

  const { swaps, two_qubit_gates: two, depth_before: before, depth_after: after, how, exact } = chipMap;
  const clean = chipMap.no_swap_error; // only with NOISE SWAP or LINK
  $('chipCost').replaceChildren(
    make('strong', { textContent: `${swaps} SWAP${swaps === 1 ? '' : 's'}` }),
    make('span', { textContent: `${how === 'yours' ? 'your mapping' : how === 'mixed' ? "your mapping, filled in by CLIQ" : "CLIQ's suggestion"} · ${two} two-qubit gate${two === 1 ? '' : 's'} · depth ${before} → ${after}${exact && swaps ? ' · fewest SWAPs possible' : ''}${clean === undefined ? '' : ` · ${(100 * clean).toFixed(1)}% chance of no SWAP error`}` }));
  $('mapLine').textContent = chipMap.map_line;
  $('chipNotes').replaceChildren(...chipMap.notes.map((n) => make('li', { textContent: n })));
  showSteps();
  showHeat();
  showCompare();
  drawBoard();
}

// The SWAPs per link in words, for those who cannot use the picture
function showHeat() {
  const busy = busyLinks(chipMap.links, chipMap.link_swaps);
  // the error rate of a link, under SWAP noise
  const rate = (a, b) => {
    const p = chipMap.link_noise?.[chipMap.links.findIndex(([x, y]) => x === a && y === b)];
    return p === undefined ? '' : ` (error ${Number(p.toFixed(6))} per SWAP)`;
  };
  $('chipHeat').hidden = !busy.length;
  $('heatText').textContent = $('heatOn').checked && busy.length
    ? `SWAPs on each link: ${busy.map(([a, b, n]) => `${a}↔${b}: ${n}${rate(a, b)}`).join(', ')}. The other links have none.` : '';
}

// The routers side by side. Asked for only while the table is open: it routes the circuit again.
function showCompare() {
  const box = $('chipCompare');
  if (!box.open || !chipMap) return;
  const { code } = read(src.value);
  const answer = cliq.mapping(code, { minimize: minimize(), compare: true });
  box.querySelector('tbody').replaceChildren(...(answer.compare ?? []).map((row) => {
    const tags = [row.used && 'shown above', row.exact && 'fewest SWAPs possible'].filter(Boolean).join(', ');
    return make('tr', {},
      make('th', { scope: 'row' }, row.router, make('small', { textContent: tags })),
      make('td', { textContent: row.swaps }),
      make('td', { textContent: row.depth }));
  }));
  const notes = answer.error ? [answer.error] : answer.notes.filter((n) => /^no .*row/.test(n));
  $('compareNotes').replaceChildren(...notes.map((n) => make('li', { textContent: n })));
}

function showSteps() {
  const steps = chipMap.steps.filter((s) => s.swaps.length);
  $('chipSteps').hidden = !steps.length;
  $('chipSteps').querySelector('summary').textContent = `Where the SWAPs happen (${steps.length} step${steps.length === 1 ? '' : 's'})`;
  $('chipSteps').querySelector('ol').replaceChildren(...steps.slice(0, 200).map((s) => {
    const b = make('button', { type: 'button', textContent: `line ${s.line}, ${stepText(s, chipMap.names)}: SWAP ${s.swaps.map(([a, c]) => `${a}↔${c}`).join(', ')}` });
    b.setAttribute('aria-pressed', 'false');
    b.onclick = () => {
      const on = !b.classList.contains('on');
      for (const x of $('chipSteps').querySelectorAll('button')) { x.classList.remove('on'); x.setAttribute('aria-pressed', 'false'); }
      b.classList.toggle('on', on);
      b.setAttribute('aria-pressed', String(on));
      // the chip qubits this gate swaps, lit in the picture
      for (const l of $('board').querySelectorAll('line')) {
        const [a, c] = l.dataset.link.split('-').map(Number);
        l.classList.toggle('lit', on && s.swaps.some(([x, y]) => (x === a && y === c) || (x === c && y === a)));
      }
    };
    return make('li', {}, b);
  }));
}

function drawBoard() {
  const { positions, links, mapping, names, chip_qubits: count } = chipMap;
  const board = $('board');
  if (picked !== null && !mapping.includes(picked)) picked = null;
  if (at >= count) at = 0;
  // Big chips keep their places apart and scroll, instead of shrinking into a blot
  const dot = count > 30 ? 22 : 36;
  const flat = positions.every(([, y]) => Math.abs(y - positions[0][1]) < 1e-9);
  const heat = $('heatOn').checked ? chipMap.link_swaps : [];
  const most = Math.max(1, ...heat);
  const room = $('chipScroll').clientWidth || 320;
  const pad = dot / 2 + 12;
  const width = Math.max(Math.min(room, count > 30 ? 560 : 460), Math.ceil((dot * (heat.some(Boolean) ? Math.max(1.35, 1 + 17 / dot) : 1.35)) / closest(positions)) + 2 * pad);
  const height = flat ? 2 * pad + 12 : width;
  board.style.width = `${width}px`;
  board.style.height = `${height}px`;
  board.style.setProperty('--dot', `${dot}px`);
  const px = ([x, y]) => [pad + x * (width - 2 * pad), flat ? height / 2 - 4 : pad + y * (height - 2 * pad)];

  const NS = 'http://www.w3.org/2000/svg';
  const svg = document.createElementNS(NS, 'svg');
  svg.setAttribute('viewBox', `0 0 ${width} ${height}`);
  svg.setAttribute('aria-hidden', 'true');
  const shape = (tag, attrs) => {
    const el = document.createElementNS(NS, tag);
    for (const [k, v] of Object.entries(attrs)) el.setAttribute(k, v);
    return el;
  };
  const labels = []; // drawn after the lines, so that no line crosses a number
  links.forEach(([a, b], i) => {
    const [x1, y1] = px(positions[a]), [x2, y2] = px(positions[b]);
    const line = shape('line', { x1, y1, x2, y2 });
    line.dataset.link = `${a}-${b}`;
    const n = heat[i] ?? 0;
    if (n) {
      // busier links are thicker and carry their number: nothing rests on colour
      line.classList.add('hot');
      line.style.setProperty('--heat', 3 + (5 * n) / most);
      const [x, y] = labelAt([x1, y1], [x2, y2]);
      const wide = 8 + 7 * String(n).length;
      const text = shape('text', { x, y, class: 'heat' });
      text.textContent = n;
      labels.push(shape('rect', { x: x - wide / 2, y: y - 8, width: wide, height: 16, rx: 8, class: 'heat' }), text);
    }
    svg.append(line);
  });
  svg.append(...labels);

  const spots = positions.map((p, i) => {
    const q = mapping.indexOf(i);
    const label = q < 0 ? String(i) : `q${q}`;
    const b = make('button', { type: 'button', className: `spot${q < 0 ? '' : ' full'}${picked === i ? ' picked' : ''}`, tabIndex: i === at ? 0 : -1 }, label);
    // the DEFINE name under the dot, when there is room for it
    const name = q < 0 ? '' : names[q].slice(names[q].indexOf(' ') + 1 || names[q].length);
    if (name && count <= 30) b.append(make('small', { textContent: name }));
    b.dataset.at = i;
    b.title = b.ariaLabel = `Chip qubit ${i}: ${q < 0 ? 'empty' : names[q]}`;
    if (q >= 0) b.setAttribute('aria-pressed', String(picked === i));
    [b.style.left, b.style.top] = px(p).map((v) => `${v}px`);
    return b;
  });
  board.replaceChildren(svg, ...spots);
}

// On a big chip the links with SWAPs may be out of sight: bring the busiest one into the box
function showBusiest() {
  const [busiest] = chipMap && $('heatOn').checked ? busyLinks(chipMap.links, chipMap.link_swaps) : [];
  if (!busiest) return;
  const box = $('chipScroll'), dot = spot(busiest[0]);
  box.scrollTo(dot.offsetLeft - box.clientWidth / 2, dot.offsetTop - box.clientHeight / 2);
}

const spot = (i) => $('board').querySelector(`[data-at="${i}"]`);

// Moves what sits on chip qubit `from` to `to` and writes the MAP line CLIQ gives for that
function place(from, to) {
  picked = null;
  if (!chipMap || from === to || !chipMap.mapping.includes(from)) { drawBoard(); spot(to)?.focus(); return; }
  const { code } = read(src.value);
  const name = chipMap.names[chipMap.mapping.indexOf(from)];
  const next = cliq.mapping(code, { map: mapArg(moveQubit(chipMap.mapping, from, to)), minimize: minimize() });
  if (next.error) { $('chipSaid').textContent = next.error; drawBoard(); return; }
  at = to;
  change(setMapLine(src.value, next.map_line));
  if (chipMap) $('chipSaid').textContent = `${name} moved to chip qubit ${to}: ${chipMap.swaps} SWAP${chipMap.swaps === 1 ? '' : 's'}.`;
  spot(to)?.focus();
}

// An edit of CHIP or MAP made by the page. Without SWAP noise these lines do not change the results, so
// fresh results stay fresh.
let change = () => {};

addEventListener('resize', () => { if (chipMap) drawBoard(); });

$('board').addEventListener('click', (e) => {
  const b = e.target.closest('.spot');
  if (!b || dragged) return;
  const i = Number(b.dataset.at);
  at = i;
  if (picked !== null) { place(picked, i); return; }
  if (chipMap.mapping.includes(i)) {
    picked = i;
    $('chipSaid').textContent = `${chipMap.names[chipMap.mapping.indexOf(i)]} picked up: choose a place for it, or press Esc.`;
    drawBoard();
    spot(i).focus();
  }
});
$('board').addEventListener('keydown', (e) => {
  const b = e.target.closest('.spot');
  if (!b) return;
  if (e.key === 'Escape' && picked !== null) { picked = null; $('chipSaid').textContent = 'Cancelled.'; drawBoard(); spot(at).focus(); }
  if (!e.key.startsWith('Arrow')) return;
  e.preventDefault();
  b.tabIndex = -1;
  at = neighbourInDirection(chipMap.positions, Number(b.dataset.at), e.key);
  spot(at).tabIndex = 0;
  spot(at).focus();
});

// Dragging, with a mouse, a pen or a finger
const under = (e) => document.elementFromPoint(e.clientX, e.clientY)?.closest('#board .spot');
function endDrag() {
  drag?.ghost?.remove();
  for (const x of $('board').querySelectorAll('.over')) x.classList.remove('over');
  drag = null;
}
$('board').addEventListener('pointerdown', (e) => {
  dragged = false;
  const b = e.target.closest('.spot.full');
  if (!b || e.button !== 0 || !e.isPrimary) return;
  drag = { from: Number(b.dataset.at), x: e.clientX, y: e.clientY, id: e.pointerId };
  b.setPointerCapture(e.pointerId);
});
$('board').addEventListener('pointermove', (e) => {
  if (!drag || e.pointerId !== drag.id) return;
  if (!drag.ghost) {
    if (Math.hypot(e.clientX - drag.x, e.clientY - drag.y) < 6) return;
    drag.ghost = make('div', { className: 'ghost', textContent: chipMap.names[chipMap.mapping.indexOf(drag.from)] });
    document.body.append(drag.ghost);
  }
  drag.ghost.style.left = `${e.clientX}px`;
  drag.ghost.style.top = `${e.clientY - 24}px`; // above the finger
  const over = under(e);
  for (const x of $('board').querySelectorAll('.spot')) x.classList.toggle('over', x === over);
});
$('board').addEventListener('pointerup', (e) => {
  if (!drag || e.pointerId !== drag.id) return;
  const { from, ghost } = drag;
  const over = under(e);
  endDrag();
  if (!ghost) return; // a tap: the click handler takes it
  dragged = true;     // and this one must not count as a tap as well
  if (over) place(from, Number(over.dataset.at));
});
$('board').addEventListener('pointercancel', endDrag);

function bars(rows) {
  return rows.map(({ label, p, extra }) =>
    `<div class="row"><span>|${label}⟩</span><span class="bar"><i style="width:${(p * 100).toFixed(2)}%"></i></span><span>${(p * 100).toFixed(1)}%<br><small>${extra}</small></span></div>`).join('');
}

const fmt = (x) => (Math.abs(x) < 5e-10 ? '0' : x.toFixed(4).replace(/\.?0+$/, ''));

// The noise report reruns the circuit once for each source of noise: only when its tab is open
let reportOf = null;
function showNoise() {
  if ($('noise').hidden || !reportOf) return;
  const { code, seed, minimize: mode } = reportOf;
  reportOf = null;
  const r = cliq.noiseReport(code, { seed, minimize: mode });
  if (r.error) { $('noise').innerHTML = `<p class="msg err">${esc(r.error)}</p>`; return; }
  const pct = (p) => `${(p * 100).toFixed(1)}%`;
  const top = r.outcomes.slice(0, 32);
  $('noise').innerHTML = `<p class="note">${r.method === 'density' ? 'Exact' : `${r.shots} shots, seed ${r.seed}`}${r.outcomes_total > top.length ? ` (top ${top.length} of ${r.outcomes_total})` : ''}</p>`
    + r.notes.map((n) => `<p class="note">${esc(n)}</p>`).join('')
    + `<p>Hellinger fidelity <b>${r.hellinger_fidelity.toFixed(4)}</b> · total variation distance ${r.total_variation.toFixed(4)}${r.state_fidelity === null ? '' : ` · state fidelity ${r.state_fidelity.toFixed(4)}`}</p>`
    + top.map((o) => `<div class="row"><span>|${o.bits}⟩</span><span class="bar"><i style="width:${(o.noisy * 100).toFixed(2)}%"></i></span><span>${pct(o.noisy)}<br><small>ideal ${pct(o.ideal)}</small></span></div>`).join('')
    + (r.sources.length ? `<h3>What hurts most</h3><ul>${r.sources.map((s) => `<li>${esc(s.source)}: ${s.gain >= 0 ? '+' : ''}${s.gain.toFixed(4)} fidelity with it off</li>`).join('')}</ul><p class="note">The gains need not add up to what all the noise costs: errors overlap.</p>` : '');
}

// Mitigation runs when asked: on the circuit of the last Run
let mitigationOf = null;
$('mitigateForm').addEventListener('submit', (event) => {
  event.preventDefault();
  if (!mitigationOf) return;
  const { code, seed, minimize: mode } = mitigationOf;
  const r = cliq.mitigate(code, $('observable').value, { method: $('method').value, seed, minimize: mode });
  if (r.error) { $('mitigated').innerHTML = `<p class="msg err">${esc(r.error)}</p>`; return; }
  const o = r.observables[0];
  const pm = (v, e) => `${v.toFixed(4)} ± ${e.toFixed(4)}`;
  $('mitigated').innerHTML = `<p>&lt;${esc(o.observable)}&gt; ideal <b>${o.ideal.toFixed(4)}</b> · raw <b>${pm(o.raw, o.raw_error)}</b> · mitigated <b>${pm(o.mitigated, o.mitigated_error)}</b></p>`
    + `<p class="note">${r.shots} shots per Pauli term, seed ${seed}.${o.scales.length ? ` Noise run ${o.scales.map((s) => `${s.scale}×: ${s.value.toFixed(4)}`).join(', ')}.` : ''}${o.clipped.length ? ` Cut back to [-1, 1]: ${esc(o.clipped.join(', '))} (the edge of the range, not a measurement).` : ''}</p>`
    + (o.warnings ?? []).map((w) => `<p class="msg err">${esc(w)}</p>`).join('');
});

function showTab(name) {
  document.querySelectorAll('.tabs button').forEach((x) => x.classList.toggle('on', x.dataset.tab === name));
  $('states').hidden = name !== 'states';
  $('shotsTab').hidden = name !== 'shots';
  $('qasm').hidden = name !== 'qasm';
  $('noise').hidden = name !== 'noise';
  $('mitigate').hidden = name !== 'mitigate';
  showNoise();
}

function run() {
  const { seed, shots } = input();
  const { error, code, lang } = showDiagnostics();
  // OpenQASM came in, so the other language to show is CLIQ
  $('other').textContent = lang === 'qasm' ? 'CLIQ' : 'OpenQASM';
  const states = $('states'), shotsTab = $('shotsTab');
  if (!error) {
    // the builder's slider: the same run, on the text cut after that step
    let part = null, total = 0;
    if (stepAt !== null && lang === 'cliq') {
      const model = cliq.diagram(code);
      if (model.ok && stepAt < model.steps) { part = cliq.diagramPrefix(code, stepAt).text ?? null; total = model.steps; }
    }
    const t0 = performance.now();
    const r = cliq.run(part ?? code, { seed, shots, minimize: hasSwapNoise(part ?? code) ? minimize() : 'swaps' });
    const ms = performance.now() - t0;
    if (!r.ok) {
      states.innerHTML = `<p class="msg err">${esc(r.error)}</p>`; shotsTab.innerHTML = '';
    } else {
      const note = r.states_total > r.states.length ? ` (top ${r.states.length} of ${r.states_total})` : '';
      const measured = r.measured.length ? `<p class="note">Measured: ${r.measured.map(([q, v]) => `q${q} = ${v}`).join(', ')}</p>` : '';
      const upTo = part === null ? (stepAt !== null && total ? '<p class="note">This step cannot be run on its own: these are the results of the whole circuit.</p>' : '')
        : `<p class="msg warn">After step ${stepAt} of ${total} (move the step slider to the end for the whole circuit).</p>`;
      states.innerHTML = upTo + `<p class="note">${r.qubits} qubit${r.qubits === 1 ? '' : 's'}, one run with seed ${r.seed}${note} · ${ms.toFixed(1)} ms</p>${measured}` +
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
  const noisy = !error && lang === 'cliq' && hasNoise(code);
  $('noiseTab').hidden = !noisy;
  reportOf = noisy ? { code, seed, minimize: hasSwapNoise(code) ? minimize() : 'swaps' } : null;
  $('noise').textContent = '';
  $('mitigateTab').hidden = !noisy;
  mitigationOf = reportOf;
  $('mitigated').textContent = '';
  if (!noisy && !($('noise').hidden && $('mitigate').hidden)) showTab('states');
  else showNoise();
  ranWith = depends();
  showStale();
}

for (const b of document.querySelectorAll('.tabs button')) b.onclick = () => showTab(b.dataset.tab);

(async () => {
  cliq = await load(new URL('./cliq.wasm', import.meta.url));
  $('version').textContent = `cliq ${cliq.version()}`;
  const examples = await (await fetch(new URL('./examples.json', import.meta.url))).json();
  const sel = $('example');
  for (const [name] of examples) sel.append(new Option(name, name));
  const mine = () => { if (sel.options[0]?.value !== MINE) sel.prepend(new Option(MINE, MINE)); sel.value = MINE; };
  // Someone's own circuit waits for Run: if it is one that hangs the tab, a reload must not run it again
  // another circuit altogether: the builder forgets its history
  const another = () => { stepAt = selLine = null; builder?.reset(); };
  const open = (circuit) => { fill(circuit); mine(); ranWith = null; for (const id of ['states', 'shotsTab', 'qasm', 'noise']) $(id).textContent = '';
    reportOf = mitigationOf = null; $('mitigated').textContent = ''; another(); showDiagnostics(); showStale(); };
  const pick = (name) => { sel.value = name; src.value = examples.find(([n]) => n === name)?.[1] ?? ''; another(); run(); };
  const fromHash = () => {
    const shared = decodeShare(location.hash);
    if (shared) { open(shared); return true; }
    const name = location.hash.slice(1);
    if (examples.some(([n]) => n === name)) { pick(name); return true; }
    return false;
  };
  const clearHash = () => { if (location.hash) history.replaceState(null, '', location.pathname + location.search); };
  chipNames = cliq.chips().map(([name]) => name).filter((n) => /^ibm_\w+$/.test(n));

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
  const typed = () => { showDiagnostics(); builder.refresh(); };
  src.addEventListener('input', () => { $('chipSaid').textContent = ''; selLine = null; clearTimeout(timer); timer = setTimeout(typed, 200); paint(); edited(); });
  for (const id of ['seed', 'shots']) $(id).addEventListener('input', edited);
  change = (text) => {
    if (text === src.value) return;
    const fresh = ranWith === depends() && !hasSwapNoise(src.value);
    clearTimeout(timer);
    src.value = text;
    if (fresh) ranWith = depends();
    showDiagnostics();
    edited();
    builder.refresh();
  };

  // Results follow the builder by themselves, unless the circuit is big
  const live = () => {
    const circuit = read(src.value);
    if (!circuit.error && (cliq.qubits(circuit.code).qubits ?? 0) <= LIVE_QUBITS) run();
    else { showDiagnostics(); showStale(); }
  };
  let stepTimer;
  builder = createBuilder($('builder'), {
    getText: () => src.value,
    setText: (text, { line }) => {
      clearTimeout(timer);
      const { scrollTop, scrollLeft } = src;
      src.value = text;
      src.scrollTop = scrollTop; src.scrollLeft = scrollLeft;
      selLine = line;
      $('chipSaid').textContent = '';
      edited();
      // short of the end, the builder asks for that step itself (showStep)
      if (stepAt === null) live(); else showDiagnostics();
    },
    describe: cliq.diagram,
    edit: cliq.diagramEdit,
    palette: cliq.palette,
    revealLine: (line) => {
      selLine = line;
      paint();
      if (line === null) return;
      // only the editor scrolls, never the page
      const high = parseFloat(getComputedStyle(src).lineHeight);
      const top = (line - 1) * high;
      if (top < src.scrollTop || top + 2 * high > src.scrollTop + src.clientHeight) src.scrollTop = Math.max(0, top - src.clientHeight / 2);
      hl.scrollTop = src.scrollTop;
    },
    showStep: (step) => {
      stepAt = step;
      clearTimeout(stepTimer);
      stepTimer = setTimeout(live, 60);
    },
  });
  // the line the cursor is on marks its gate
  const cursorLine = () => builder.highlightLine(document.activeElement === src ? src.value.slice(0, src.selectionStart).split('\n').length : null);
  for (const type of ['keyup', 'click', 'focus', 'blur', 'input']) src.addEventListener(type, cursorLine);
  // the editor's own undo does not know the builder's edits
  src.addEventListener('keydown', (e) => {
    const key = e.key.toLowerCase();
    if (!(e.ctrlKey || e.metaKey) || (key !== 'z' && key !== 'y')) return;
    const by = key === 'y' || e.shiftKey ? 1 : -1;
    if (!builder.ownsUndo()) return;
    e.preventDefault();
    builder[by < 0 ? 'undo' : 'redo']();
  });
  for (const radio of document.querySelectorAll('input[name=minimize]')) {
    radio.onchange = () => {
      picked = null;
      showDiagnostics();
      showStale();
      $('chipSaid').textContent = chipMap ? `Minimising ${minimize() === 'depth' ? 'depth' : 'SWAPs'}: ${chipMap.swaps} SWAP${chipMap.swaps === 1 ? '' : 's'}, depth ${chipMap.depth_after}.` : '';
    };
  }
  $('heatOn').onchange = () => { if (chipMap) { showHeat(); drawBoard(); showBusiest(); } };
  $('chipCompare').ontoggle = showCompare;
  $('chipShape').onchange = () => {
    $('chipSaid').textContent = '';
    change(setChipLine(src.value, $('chipShape').value || null));
    showBusiest();
  };
  $('chipAuto').onclick = () => { picked = null; change(setMapLine(src.value, null)); $('chipSaid').textContent = chipMap ? `CLIQ's suggestion: ${chipMap.swaps} SWAP${chipMap.swaps === 1 ? '' : 's'}.` : ''; };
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
