// The click-and-drag circuit builder (ADR-071). One self-contained component for every page that
// shows a CLIQ circuit: the playground, the guide book and a VS Code webview. The CLIQ text is the
// only model: what is drawn comes from the host's `describe`, every change from its `edit` (both the
// Rust core). Nothing here parses CLIQ, and nothing is built with innerHTML.
//
// host = {
//   getText(): string,
//   setText(text, { message, line, textEdit }): void | Promise,   // apply an edit of the diagram or an undo
//   describe(text), edit(text, edit), palette(),                  // the core's answers; may return promises
//   revealLine?(line | null),        // a gate was selected: mark its line in the editor
//   showStep?(at | null),            // the step slider moved; null is the whole circuit
//   undo?(), redo?(),                // for hosts with their own history (VS Code)
// }

const WIDE = 56, HIGH = 46, TOP = 20;   // a column, a wire, the row of step numbers
const MAX_WIRES = 24;
const MAX_DRAWN = 1024;
const HISTORY = 200;
const SVG = 'http://www.w3.org/2000/svg';

const ABOUT = {
  H: 'Hadamard: equal superposition', X: 'NOT: flips the qubit', Y: 'Pauli Y', Z: 'Pauli Z: flips the phase of 1',
  S: 'quarter turn of phase', T: 'eighth turn of phase', Sdg: 'S backwards', Tdg: 'T backwards',
  SX: 'square root of X', SXdg: 'SX backwards', I: 'identity: does nothing', Rx: 'rotation about x',
  Ry: 'rotation about y', Rz: 'rotation about z', Ph: 'phase', RPh: 'phase', P: 'phase on 1', U1: 'phase (OpenQASM u1)',
  U2: 'OpenQASM u2', U3: 'any one-qubit gate', U: 'any one-qubit gate', SWAP: 'swaps two qubits', ISWAP: 'swaps with a phase i',
  RXX: 'two-qubit xx rotation', RYY: 'two-qubit yy rotation', RZZ: 'two-qubit zz rotation', MEASURE: 'measure the qubit',
  CX: 'controlled NOT (CNOT)', CCX: 'Toffoli: NOT when both controls are 1', CSWAP: 'Fredkin: controlled swap',
};
const DEFAULT_ANGLES = ['', 'pi/2', 'pi/2,0', 'pi/2,0,0'];

/** How a palette entry is named: X with two controls is CCX. */
export const gateName = ({ gate, controls }) => (gate === 'MEASURE' ? gate : 'C'.repeat(controls) + gate);

/** The palette plus the file's own matrix gates, filtered by the search words. */
export function paletteEntries(palette, matrices, search = '') {
  const all = [
    ...palette,
    ...(matrices ?? []).map((m) => ({ gate: m.name, controls: 0, targets: m.qubits, angles: 0, matrix: true })),
  ].map((e) => {
    const name = gateName(e);
    const about = e.matrix ? `your matrix gate, ${e.targets} qubit${e.targets > 1 ? 's' : ''}`
      : ABOUT[name] ?? (e.controls ? `controlled ${e.gate}` : e.gate);
    return { ...e, name, about };
  });
  const words = search.toLowerCase().split(/\s+/).filter(Boolean);
  const found = all.filter((e) => words.every((w) => `${e.name} ${e.about} ${e.matrix ? 'matrix custom' : ''}`.toLowerCase().includes(w)));
  const q = words.join(' ');
  const rank = (e) => (e.name.toLowerCase() === q ? 0 : e.name.toLowerCase().startsWith(q) ? 1 : 2);
  return q ? found.sort((a, b) => rank(a) - rank(b)) : found;
}

/** Whether a gate may be put before drawn column `g` (`g` = number of columns: at the end). */
export function gapOk(model, g) {
  const cols = model.columns;
  if (g >= cols.length) return model.insert_at.includes(model.steps);
  return model.insert_at.includes(cols[g].step) && (g === 0 || cols[g - 1].step !== cols[g].step);
}
export const gapStep = (model, g) => (g >= model.columns.length ? model.steps : model.columns[g].step);

/** The wires of a gate after its part (`{role: 'controls'|'targets', i}`) is put on wire `w`;
 * a wire the gate already uses trades places with it. */
export function movedWires(column, { role, i }, w) {
  const controls = [...column.controls], targets = [...column.targets];
  const lists = { controls, targets };
  const from = lists[role][i];
  if (from !== w) {
    for (const list of [controls, targets]) {
      const j = list.indexOf(w);
      if (j >= 0) list[j] = from;
    }
    lists[role][i] = w;
  }
  return { controls, targets };
}

function el(tag, props = {}, ...children) {
  const node = document.createElement(tag);
  for (const [k, v] of Object.entries(props)) {
    if (v === undefined || v === null) continue;
    if (k === 'class') node.className = v;
    else if (k === 'text') node.textContent = v;
    else if (k.includes('-') || k === 'role') node.setAttribute(k, v);
    else node[k] = v;
  }
  node.append(...children.filter((c) => c !== null && c !== undefined));
  return node;
}
const button = (text, props = {}) => el('button', { type: 'button', text, ...props });
const place = (node, left, top, width, height) => {
  Object.assign(node.style, { left: `${left}px`, top: `${top}px` });
  if (width !== undefined) node.style.width = `${width}px`;
  if (height !== undefined) node.style.height = `${height}px`;
  return node;
};
const middle = (w) => TOP + w * HIGH + HIGH / 2;

export function createBuilder(root, host, options = {}) {
  let palette = [];
  let model = null;          // the last good description
  let modelText = null;      // the text it is of
  let broken = null;         // why the current text is not drawn
  let extra = 0;             // empty wires added by hand (view only until a gate lands)
  let armed = null;          // a palette entry being placed: { entry, wires: [], gap }
  let moving = null;         // a picked-up gate: { column, part, col }
  let selected = null;       // { line, step, role, i, wire }
  let cursor = { x: 0, w: 0 };
  let cursorLine = null;     // the editor's line, to mark its gates
  let at = null;             // the slider: steps run, or null for all
  let drag = null, justDragged = false;
  let seq = 0, busy = false, dead = false;
  let wrote = false;         // the text was set from here, so the editor's own undo is no longer whole
  let keys = false;          // the keyboard is in use: show where it is
  let history = [], pos = -1, typedAt = 0;

  // ---- the parts --------------------------------------------------------------------------------
  const undoB = button('Undo', { title: 'Undo (Ctrl+Z)' });
  const redoB = button('Redo', { title: 'Redo (Ctrl+Y)' });
  const moveB = button('Move', { title: 'Then click where it goes (or drag the gate)' });
  const dupB = button('Duplicate', { title: 'Ctrl+D' });
  const delB = button('Delete', { title: 'Delete key' });
  const wireB = button('+ Wire', { title: 'An empty wire; it is written when a gate lands on it' });
  const angleInput = el('input', { class: 'cb-angle', type: 'text', maxLength: 200, spellcheck: false, autocapitalize: 'off', 'aria-label': 'Angle, for example pi/4' });
  const angleB = button('Set', { title: 'Write this angle' });
  const angleBox = el('span', { class: 'cb-anglebox', hidden: true }, el('span', { text: 'Angle', 'aria-hidden': 'true' }), angleInput, angleB);
  const bar = el('div', { class: 'cb-bar', role: 'toolbar', 'aria-label': 'Circuit editing' }, undoB, redoB, moveB, dupB, delB, wireB, angleBox);
  const search = el('input', { class: 'cb-search', type: 'search', placeholder: 'Find a gate', 'aria-label': 'Find a gate' });
  const matrixB = button('+ Matrix', { title: 'Define your own gate from its matrix' });
  const gates = el('div', { class: 'cb-gates', role: 'group', 'aria-label': 'Gates' });
  const pal = el('div', { class: 'cb-palette' }, el('div', { class: 'cb-find' }, search, matrixB), gates);
  const said = el('p', { class: 'cb-status', role: 'status' });
  const problem = el('p', { class: 'cb-problem', hidden: true });
  const labels = el('div', { class: 'cb-labels', 'aria-hidden': 'true' });
  const track = el('div', { class: 'cb-track' });
  const view = el('div', {
    class: 'cb-view', tabIndex: 0, role: 'application',
    'aria-label': 'Circuit diagram. Arrows move, a gate letter chooses a gate, Enter places or picks up, Delete removes, Escape cancels.',
  }, el('div', { class: 'cb-sheet' }, labels, track));
  const slider = el('input', { type: 'range', min: 0, max: 0, value: 0, 'aria-label': 'Run the circuit up to a step' });
  const sliderText = el('output', { class: 'cb-stepText' });
  const steps = el('div', { class: 'cb-steps' }, el('span', { text: 'Step', 'aria-hidden': 'true' }), slider, sliderText);
  steps.hidden = !host.showStep;
  const box = el('div', { class: 'cb' }, bar, pal, problem, view, steps, said);

  // the custom matrix dialog
  const nameInput = el('input', { type: 'text', maxLength: 32, spellcheck: false, autocapitalize: 'off' });
  const sizeSel = el('select', {}, ...[['2', '1 qubit (2x2)'], ['4', '2 qubits (4x4)'], ['8', '3 qubits (8x8)']].map(([v, t]) => el('option', { value: v, text: t })));
  const grid = el('div', { class: 'cb-matrix' });
  const dialogError = el('p', { class: 'cb-problem', role: 'alert' });
  const cancelB = button('Cancel');
  const addB = button('Add gate', { class: 'cb-main' });
  const dialog = el('dialog', { class: 'cb-dialog', 'aria-label': 'New gate from a matrix' },
    el('h3', { text: 'New gate from a matrix' }),
    el('p', { class: 'cb-note', text: 'Entries like 0, 1, -i, 0.5+0.5i or 1/sqrt2. The matrix must be unitary.' }),
    el('label', {}, 'Name ', nameInput), el('label', {}, 'Size ', sizeSel),
    el('div', { class: 'cb-scroll' }, grid), dialogError, el('div', { class: 'cb-actions' }, cancelB, addB));
  box.append(dialog);
  root.append(box);

  const say = (text, bad = false) => {
    said.classList.toggle('cb-bad', bad);
    // emptied first, so that the same message is announced again
    said.textContent = '';
    said.textContent = text;
  };

  // ---- what is drawn ----------------------------------------------------------------------------
  // never fewer than two, so that a two-qubit gate has somewhere to go after the first gate lands
  // a circuit already wider than the simulator takes shows all its wires (CLIQ draws up to 1024)
  const most = (qubits = model?.qubits ?? 0) => (qubits > MAX_WIRES ? MAX_DRAWN : MAX_WIRES);
  const wires = () => Math.min(most(), Math.max((model?.qubits ?? 0) + extra, 2));
  const wireName = (w) => model?.names[w] ? `q${w} ${model.names[w]}` : `q${w}`;
  const editable = () => model !== null && !broken;
  const columnOf = (s) => (s && model ? model.columns.findIndex((c) => c.line === s.line && c.step === s.step && c.targets) : -1);
  const describeColumn = (c) => {
    if (!c.targets) return c.label;
    const on = (l) => l.map(wireName).join(' and ');
    return `${c.controls.length ? 'C'.repeat(c.controls.length) : ''}${c.label} on ${on(c.targets)}${c.controls.length ? `, controlled by ${on(c.controls)}` : ''}, line ${c.line}${c.locked ? `, locked: this gate ${c.locked}` : ''}`;
  };

  function symbol(c, q, col) {
    const ci = c.controls.indexOf(q), ti = c.targets.indexOf(q);
    const role = ci >= 0 ? 'controls' : 'targets', i = ci >= 0 ? ci : ti;
    let cls = 'cb-part', text = '', sub = null;
    if (role === 'controls') cls += ' cb-dot';
    else if (c.kind === 'measure') { cls += ' cb-box cb-measure'; text = 'M'; }
    else if (c.gate === 'SWAP') { cls += ' cb-cross'; text = '×'; }
    else if (c.gate === 'X' && c.controls.length) { cls += ' cb-plus'; text = '+'; }
    else {
      cls += ' cb-box';
      text = c.gate;
      sub = c.angle ?? (c.params.length ? c.params.map((p) => Number(p.toFixed(3))).join(',') : null);
    }
    if (c.locked) cls += ' cb-locked';
    const b = button('', { class: cls, tabIndex: -1, title: c.locked ? `This gate ${c.locked}` : `${c.label} (line ${c.line})`, 'aria-label': describeColumn(c) });
    if (text) b.append(el('span', { text }));
    if (sub !== null) b.append(el('small', { text: sub }));
    b.dataset.col = col;
    b.dataset.role = role;
    b.dataset.i = i;
    b.dataset.w = q;
    return place(b, col * WIDE + WIDE / 2, middle(q));
  }

  function draw() {
    const n = wires();
    const cols = model?.columns ?? [];
    const width = (cols.length + 1) * WIDE, height = TOP + n * HIGH;
    const svg = document.createElementNS(SVG, 'svg');
    svg.setAttribute('width', width);
    svg.setAttribute('height', height);
    svg.setAttribute('aria-hidden', 'true');
    const line = (x1, y1, x2, y2, cls) => {
      const l = document.createElementNS(SVG, 'line');
      for (const [k, v] of Object.entries({ x1, y1, x2, y2, class: cls })) l.setAttribute(k, v);
      svg.append(l);
    };
    for (let w = 0; w < n; w++) line(0, middle(w), width, middle(w), w < (model?.qubits ?? 0) ? 'cb-wire' : 'cb-wire cb-new');
    const nodes = [svg];
    const chosen = columnOf(selected);
    cols.forEach((c, i) => {
      const x = i * WIDE + WIDE / 2;
      const mark = `cb-col${c.locked ? ' cb-lockedcol' : ''}${i === chosen ? ' cb-sel' : ''}${c.line === cursorLine ? ' cb-here' : ''}${at !== null && c.step >= at ? ' cb-later' : ''}`;
      const group = el('div', { class: mark });
      if (i === 0 || cols[i - 1].step !== c.step) group.append(place(el('span', { class: 'cb-num', text: c.step + 1 }), i * WIDE, 0, WIDE));
      group.append(place(el('div', { class: 'cb-band' }), i * WIDE, TOP, WIDE, n * HIGH));
      if (c.targets) {
        const all = [...c.controls, ...c.targets];
        const lo = Math.min(...all), hi = Math.max(...all);
        if (hi > lo && (c.controls.length || c.joint)) group.append(place(el('div', { class: `cb-link${c.locked ? ' cb-locked' : ''}` }), x, middle(lo), undefined, (hi - lo) * HIGH));
        for (const q of all) group.append(symbol(c, q, i));
      } else {
        const tag = el('div', { class: `cb-marker cb-${c.kind}`, title: `${c.label}: ${c.locked ?? ''}`, role: 'note', 'aria-label': `${c.label}, line ${c.line}` }, el('span', { text: c.label.replace(/^\[for\] /, '').replace(/ \(iteration.*$/, '') }));
        tag.dataset.col = i;
        group.append(place(tag, i * WIDE + 6, TOP + 4, WIDE - 12, n * HIGH - 8));
      }
      nodes.push(group);
    });
    if (!cols.length) nodes.push(place(el('p', { class: 'cb-empty', text: 'Pick a gate, then click a wire.' }), 8, TOP + 4));
    track.replaceChildren(...nodes, overlay);
    track.style.width = `${width}px`;
    track.style.height = `${height}px`;
    labels.style.height = `${height}px`;
    labels.replaceChildren(...Array.from({ length: n }, (_, w) => place(el('span', { text: wireName(w) }), 0, middle(w) - 9)));
    box.classList.toggle('cb-stale', broken !== null);
    preview();
  }

  // Everything that only says what is going on, drawn over the circuit so that nothing shifts
  const overlay = el('div', { class: 'cb-overlay', 'aria-hidden': 'true' });
  function preview(point) {
    const nodes = [];
    const n = model?.columns.length ?? 0;
    const ghost = (x, w, text, ok) => place(el('div', { class: `cb-drop${ok ? '' : ' cb-no'}`, text }), x, middle(w));
    const insertion = (g, w, text, ok = gapOk(model, g)) => {
      if (g < n) nodes.push(place(el('div', { class: `cb-gap${ok ? '' : ' cb-no'}` }), g * WIDE - 2, TOP, undefined, wires() * HIGH));
      nodes.push(ghost(g < n ? g * WIDE : n * WIDE + WIDE / 2, w, text, ok));
    };
    if (armed && model) {
      // wires already chosen stay shown while the rest are picked
      const x = (g) => (g < n ? g * WIDE : n * WIDE + WIDE / 2);
      armed.wires.forEach((w, k) => nodes.push(ghost(x(armed.gap), w, k < armed.entry.controls ? '●' : armed.entry.name.slice(armed.entry.controls), true)));
      if (point && (armed.gap === null || !armed.wires.includes(point.w))) {
        insertion(armed.gap ?? point.gap, point.w, armed.wires.length < armed.entry.controls ? '●' : armed.entry.gate === 'MEASURE' ? 'M' : armed.entry.gate);
      }
    } else if (moving && point) {
      const text = moving.part.role === 'controls' ? '●' : moving.column.label.split('(')[0];
      if (point.gap === null) nodes.push(ghost(moving.col * WIDE + WIDE / 2, point.w, text, true));
      else insertion(point.gap, point.w, text);
    }
    if (keys && document.activeElement === view) nodes.push(place(el('div', { class: 'cb-cursor' }), cursor.x * WIDE + 3, middle(cursor.w) - HIGH / 2 + 2, WIDE - 6, HIGH - 4));
    overlay.replaceChildren(...nodes);
  }
  // where the keyboard's cursor would drop what is held
  const atCursor = () => ({
    w: cursor.w,
    gap: moving ? (cursor.x === moving.col ? null : cursor.x < moving.col ? cursor.x : cursor.x + 1) : cursor.x,
  });
  const keyPreview = () => preview(armed || moving ? atCursor() : undefined);

  function drawPalette() {
    const entries = paletteEntries(palette, model?.matrices, search.value);
    const names = JSON.stringify(entries.map((e) => e.name));
    // the same gates keep their buttons: the focus, the scroll and a finger that is dragging one stay
    if (gates.dataset.names !== names) {
      gates.dataset.names = names;
      gates.replaceChildren(...entries.map((e) => {
        const b = button(e.name === 'MEASURE' ? 'M' : e.name, { class: `cb-gate${e.matrix ? ' cb-own' : ''}`, title: `${e.name}: ${e.about}`, 'aria-label': `${e.name}, ${e.about}` });
        b.dataset.gate = e.name;
        return b;
      }));
      if (!entries.length) gates.append(el('span', { class: 'cb-note', text: 'No gate of that name.' }));
    }
    for (const b of gates.querySelectorAll('.cb-gate')) {
      b.setAttribute('aria-pressed', String(armed?.entry.name === b.dataset.gate));
      b.disabled = !editable();
    }
  }
  const entryNamed = (name) => paletteEntries(palette, model?.matrices).find((e) => e.name === name);

  function controls() {
    const focused = document.activeElement;
    const i = columnOf(selected);
    const c = i < 0 ? null : model.columns[i];
    const can = editable() && c !== null && !c.locked;
    undoB.disabled = !host.undo && pos <= 0;
    redoB.disabled = !host.redo && pos >= history.length - 1;
    moveB.disabled = dupB.disabled = delB.disabled = !can;
    moveB.setAttribute('aria-pressed', String(moving !== null));
    wireB.disabled = !editable() || wires() >= most();
    matrixB.disabled = !editable();
    const wants = armed ? armed.entry.angles : can && c.angle !== null ? -1 : 0;
    angleBox.hidden = !wants;
    angleB.hidden = wants !== -1;
    if (wants === -1 && document.activeElement !== angleInput) angleInput.value = c.angle;
    // a button that just switched off must not take the keyboard with it
    if (bar.contains(focused) && (focused.disabled || focused.closest('[hidden]'))) view.focus({ preventScroll: true });
  }

  function show() { draw(); drawPalette(); controls(); sliderShow(); }

  // ---- the step slider --------------------------------------------------------------------------
  const stops = () => model?.insert_at ?? [0];
  function sliderShow() {
    const list = stops();
    const was = at;
    if (at !== null) {
      at = list.filter((s) => s <= at).at(-1) ?? 0;
      if (at >= (model?.steps ?? 0)) at = null;
    }
    slider.max = list.length - 1;
    slider.value = at === null ? list.length - 1 : list.indexOf(at);
    slider.disabled = !editable() || !model.steps;
    const total = model?.steps ?? 0;
    sliderText.textContent = at === null ? `all ${total}` : `${at} of ${total}`;
    slider.setAttribute('aria-valuetext', at === null ? `the whole circuit, ${total} steps` : `after step ${at} of ${total}`);
    // the slider moved by itself (its step is gone): the host's results must follow
    if (at !== was) host.showStep?.(at);
  }
  slider.oninput = () => {
    const s = stops()[Number(slider.value)];
    at = s >= model.steps ? null : s;
    draw();
    sliderShow();
    host.showStep?.(at);
  };

  // ---- reading the text -------------------------------------------------------------------------
  async function refresh(origin = 'typed') {
    const mine = ++seq;
    const text = host.getText();
    remember(text, origin);
    const d = await host.describe(text);
    if (dead || mine !== seq) return;
    // typed since the last drawing: what was selected or picked up may now be another gate
    if (origin === 'typed' && modelText !== null && text !== modelText) {
      if (selected) host.revealLine?.(null);
      selected = moving = null;
      if (armed) armed = { entry: armed.entry, wires: [], gap: null };
      endDrag();
    }
    if (d.ok) {
      model = d;
      modelText = text;
      broken = null;
      // what to do first, for someone who has not tried it (an empty diagram says so itself)
      if (origin === 'load' && d.columns.length) said.textContent = 'Pick a gate, then click a wire. Or drag it there.';
      extra = Math.max(0, Math.min(extra, most(d.qubits) - d.qubits));
      if (columnOf(selected) < 0) selected = null;
      cursor = { x: Math.min(cursor.x, d.columns.length), w: Math.min(cursor.w, wires() - 1) };
    } else {
      broken = d.error;
      armed = moving = selected = null;
      endDrag();
    }
    if (moving && model.columns[moving.col]?.line !== moving.column.line) moving = null;
    problem.hidden = !broken;
    problem.textContent = broken ? `${broken}${model ? ' (showing the last diagram that worked)' : ''}` : '';
    const stood = at;
    show();
    // after an edit of the diagram, the results are still those of the slider's step
    if ((origin === 'diagram' || origin === 'history') && at !== null && at === stood) host.showStep?.(at);
  }

  // ---- history ----------------------------------------------------------------------------------
  function remember(text, origin) {
    if (history[pos]?.text === text) return;
    const now = Date.now();
    // a run of typing is one step back
    const merge = origin === 'typed' && history[pos]?.origin === 'typed' && pos === history.length - 1 && pos > 0 && now - typedAt < 1000;
    typedAt = now;
    history.length = merge ? pos : pos + 1;
    history.push({ text, origin });
    if (history.length > HISTORY) history.shift();
    pos = history.length - 1;
  }
  async function travel(by) {
    const own = by < 0 ? host.undo : host.redo;
    if (own) {
      await own();
      return say(by < 0 ? 'Undone.' : 'Redone.');
    }
    // what was typed since the last read counts as a step of its own
    remember(host.getText(), 'typed');
    const next = history[pos + by];
    if (!next) return say(by < 0 ? 'Nothing to undo.' : 'Nothing to redo.');
    pos += by;
    typedAt = 0;
    wrote = true;
    armed = moving = selected = null;
    host.revealLine?.(null);
    await host.setText(next.text, { message: by < 0 ? 'Undone.' : 'Redone.', line: null, textEdit: null });
    await refresh('history');
    say(by < 0 ? 'Undone.' : 'Redone.');
  }

  // ---- editing ----------------------------------------------------------------------------------
  async function apply(edit, keep) {
    if (busy) return false;
    busy = true;
    try {
      if (host.getText() !== modelText) {
        await refresh();
        // a matrix definition means the same anywhere; a place or a gate chosen before does not
        if (edit.op !== 'matrix') { say(broken ?? 'The text changed: choose again.', true); return false; }
      }
      if (!editable()) { say(broken ?? 'Nothing to edit yet.', true); return false; }
      const before = host.getText();
      const r = await host.edit(before, edit);
      if (!r.ok) { say(r.error, true); return false; }
      if (host.getText() !== before) { say('The text changed meanwhile: try again.', true); return false; }
      selected = null;
      wrote = true;
      await host.setText(r.text, { message: r.message, line: r.line, textEdit: r.edit });
      await refresh('diagram');
      if (keep !== undefined && r.line !== null) choose(model.columns.findIndex((c) => c.line === r.line && c.targets?.concat(c.controls).includes(keep)), keep);
      say(`${r.message.charAt(0).toUpperCase()}${r.message.slice(1)}.`);
      return true;
    } finally {
      busy = false;
    }
  }

  function choose(col, w) {
    const c = model?.columns[col];
    if (!c?.targets) { selected = null; host.revealLine?.(null); } else {
      const ci = c.controls.indexOf(w), ti = c.targets.indexOf(w);
      const role = ci >= 0 ? 'controls' : 'targets', i = Math.max(ci >= 0 ? ci : ti, 0);
      selected = { line: c.line, step: c.step, role, i, wire: c[role][i] };
      cursor = { x: col, w: selected.wire };
      host.revealLine?.(c.line);
    }
    draw();
    controls();
  }

  // the parts of an edit that say which gate is meant
  const which = (c, s) => ({ step: c.step, line: c.line, ...(c.splittable && s.role === 'targets' ? { target: c.targets[s.i] } : {}) });

  function cancel() {
    if (!armed && !moving) return false;
    armed = moving = null;
    say('Cancelled.');
    show();
    return true;
  }

  function arm(entry) {
    if (armed?.entry.name === entry.name) { cancel(); return; }
    moving = null;
    selected = null;
    armed = { entry, wires: [], gap: null };
    angleInput.value = DEFAULT_ANGLES[entry.angles] ?? '';
    say(`${entry.name} chosen: ${next()} Escape cancels.`);
    show();
    if (document.activeElement === view) keyPreview();
  }
  // what the chosen gate still needs
  function next() {
    const { entry, wires: chosen } = armed;
    const k = chosen.length;
    if (k < entry.controls) return `choose ${entry.controls > 1 ? `control ${k + 1}` : 'the control'}.`;
    return `choose ${entry.targets > 1 ? `target ${k - entry.controls + 1}` : entry.controls ? 'the target' : 'a place on a wire'}.`;
  }

  // one more wire (or the place) for the chosen gate
  async function put(gap, w) {
    const { entry } = armed;
    if (armed.gap === null) {
      if (!gapOk(model, gap)) return say('A gate cannot go there: that is inside a loop, block or macro.', true);
      armed.gap = gap;
    }
    if (armed.wires.includes(w)) return say(`${wireName(w)} is already used by this gate: choose another wire.`, true);
    armed.wires.push(w);
    if (armed.wires.length < entry.controls + entry.targets) {
      say(`${wireName(w)} chosen. Now ${next()}`);
      preview();
      return;
    }
    const edit = {
      op: 'insert', gate: entry.gate,
      controls: armed.wires.slice(0, entry.controls), targets: armed.wires.slice(entry.controls),
      at: gapStep(model, armed.gap),
    };
    if (entry.angles) edit.angle = angleInput.value;
    const kept = armed;
    armed = null;
    if (await apply(edit, w)) cursor = { x: Math.min(kept.gap + 1, model.columns.length), w };
    else { armed = { ...kept, wires: [], gap: null }; }
    show();
    keyPreview();
  }

  function pickUp(col, part) {
    const c = model.columns[col];
    if (!c?.targets || !editable()) return false;
    if (c.locked) { say(`This gate ${c.locked}, so it is locked.`, true); return false; }
    armed = null;
    moving = { column: c, part, col };
    return true;
  }

  async function drop({ gap, w }) {
    const { column: c, part } = moving;
    moving = null;
    const moved = movedWires(c, part, w);
    const same = JSON.stringify(moved) === JSON.stringify({ controls: c.controls, targets: c.targets });
    if (gap === null && same) { say('Left where it was.'); show(); return; }
    const edit = { op: 'move', ...which(c, part), controls: moved.controls, targets: edit_targets(c, part, moved) };
    if (gap !== null) {
      if (!gapOk(model, gap)) { say('A gate cannot go there: that is inside a loop, block or macro.', true); show(); return; }
      edit.at = gapStep(model, gap);
    }
    if (!await apply(edit, w)) show();
  }
  // of a line on several targets, only the one gate is named
  const edit_targets = (c, part, moved) => (c.splittable && part.role === 'targets' ? [moved.targets[part.i]] : moved.targets);

  const act = (op) => {
    const i = columnOf(selected);
    if (i < 0 || !editable()) return say('Select a gate first.');
    const c = model.columns[i];
    if (c.locked) return say(`This gate ${c.locked}, so it is locked.`, true);
    armed = moving = null;
    const { wire } = selected;
    apply({ op, ...which(c, selected) }, op === 'delete' ? undefined : wire).then(() => { if (op === 'delete') host.revealLine?.(null); });
  };

  const setAngle = () => {
    const i = columnOf(selected);
    if (i < 0 || armed) return;
    const c = model.columns[i];
    if (angleInput.value.trim() !== c.angle) apply({ op: 'angle', step: c.step, line: c.line, angle: angleInput.value }, selected.wire);
  };
  angleB.onclick = setAngle;
  angleInput.onkeydown = (e) => {
    if (e.key === 'Enter') { e.preventDefault(); if (armed) view.focus(); else setAngle(); }
  };

  undoB.onclick = () => travel(-1);
  redoB.onclick = () => travel(1);
  delB.onclick = () => act('delete');
  dupB.onclick = () => act('duplicate');
  wireB.onclick = () => { extra = wires() - (model?.qubits ?? 0) + 1; show(); say(`Added wire q${wires() - 1}. It is written when a gate lands on it.`); };
  moveB.onclick = () => {
    if (moving) return cancel();
    const i = columnOf(selected);
    if (i >= 0 && pickUp(i, selected)) { say('Now click where it goes. Escape cancels.'); controls(); preview(); }
  };

  search.oninput = drawPalette;
  search.onkeydown = (e) => {
    if (e.key === 'Enter') {
      e.preventDefault();
      const first = gates.querySelector('[data-gate]');
      if (first && !first.disabled) { view.focus(); if (armed?.entry.name !== first.dataset.gate) arm(entryNamed(first.dataset.gate)); }
    } else if (e.key === 'Escape' && !search.value) cancel();
  };

  // ---- pointer: click and drag, mouse, pen and finger -------------------------------------------
  // The place under the pointer, or null outside the diagram
  function pointAt(e, forMove = moving) {
    const v = view.getBoundingClientRect();
    if (e.clientX < v.left || e.clientX > v.right || e.clientY < v.top || e.clientY > v.bottom) return null;
    const r = track.getBoundingClientRect();
    const x = e.clientX - r.left, y = e.clientY - r.top;
    const n = model.columns.length;
    const w = Math.max(0, Math.min(wires() - 1, Math.floor((y - TOP) / HIGH)));
    const col = Math.max(0, Math.min(n, Math.floor(x / WIDE)));
    const gap = forMove && col === forMove.col ? null : x >= n * WIDE ? n : Math.max(0, Math.min(n, Math.round(x / WIDE)));
    return { gap, w, col };
  }

  function endDrag() {
    if (!drag) return;
    drag.ghost?.remove();
    clearInterval(drag.timer);
    drag = null;
  }

  function down(e) {
    justDragged = false;
    if (keys) { keys = false; preview(); }
    if (e.button !== 0 || !e.isPrimary || !editable()) return;
    const gate = e.target.closest('.cb-gate');
    const part = e.target.closest('.cb-part');
    if (!gate && (!part || model.columns[part.dataset.col].locked)) return;
    drag = { id: e.pointerId, x: e.clientX, y: e.clientY, source: gate ?? part, gate: gate?.dataset.gate, col: part ? Number(part.dataset.col) : null, part: part && { role: part.dataset.role, i: Number(part.dataset.i) } };
  }

  function move(e) {
    if (!drag || e.pointerId !== drag.id) {
      // a chosen gate follows a hovering mouse
      if (!drag && (armed || moving) && e.pointerType === 'mouse' && track.contains(e.target)) preview(pointAt(e) ?? undefined);
      return;
    }
    if (!drag.ghost) {
      if (Math.hypot(e.clientX - drag.x, e.clientY - drag.y) < 7) return;
      if (drag.gate) {
        armed = null;
        arm(entryNamed(drag.gate));
      } else if (!pickUp(drag.col, drag.part)) { endDrag(); return; }
      drag.ghost = el('div', { class: 'cb-ghost', text: drag.gate ?? (drag.part.role === 'controls' ? '●' : moving.column.label.split('(')[0]) });
      box.append(drag.ghost);
      // near an edge of the diagram, it scrolls under the pointer
      drag.timer = setInterval(() => {
        const v = view.getBoundingClientRect(), p = drag?.last;
        if (!p || p.clientY < v.top || p.clientY > v.bottom) return;
        const by = p.clientX > v.right - 40 ? 12 : p.clientX < v.left + 80 ? -12 : 0;
        if (by) { view.scrollLeft += by; preview(pointAt(p) ?? undefined); }
      }, 30);
    }
    drag.last = { clientX: e.clientX, clientY: e.clientY };
    place(drag.ghost, e.clientX, e.clientY - (e.pointerType === 'touch' ? 44 : 20));
    preview(pointAt(e) ?? undefined);
  }

  async function up(e) {
    if (!drag || e.pointerId !== drag.id) return;
    const dragged = !!drag.ghost;
    endDrag();
    if (!dragged) return; // a tap: the click handler takes it
    justDragged = true;
    setTimeout(() => { justDragged = false; }, 0);
    const p = pointAt(e);
    // a drop outside the diagram changes nothing: only Delete deletes
    if (!p) { cancel(); return; }
    if (moving) await drop(p);
    else if (armed) await put(p.gap, p.w);
  }
  const lost = () => { if (drag?.ghost) cancel(); endDrag(); };

  box.addEventListener('pointerdown', down);
  document.addEventListener('pointermove', move);
  document.addEventListener('pointerup', up);
  document.addEventListener('pointercancel', lost);
  // a finger dragging a gate must not scroll the page
  const still = (e) => { if (drag?.ghost && e.cancelable) e.preventDefault(); };
  box.addEventListener('touchmove', still, { passive: false });
  box.addEventListener('contextmenu', (e) => { if (e.target.closest('.cb-part, .cb-gate')) e.preventDefault(); });

  box.addEventListener('click', (e) => {
    const gate = e.target.closest('.cb-gate');
    if (!gate || justDragged) return;
    arm(entryNamed(gate.dataset.gate));
    // chosen with the keyboard: go on to the diagram
    if (armed && e.detail === 0) view.focus();
  });

  track.addEventListener('click', (e) => {
    if (justDragged || !model) return;
    // so that Delete and the arrows work from here (what was clicked is drawn anew)
    view.focus({ preventScroll: true });
    if (!editable()) return say(broken, true);
    const p = pointAt(e) ?? { gap: 0, w: 0, col: 0 };
    const part = e.target.closest('.cb-part');
    if (armed) { put(p.gap, p.w); return; }
    if (moving) { drop(p); return; }
    const marker = e.target.closest('.cb-marker');
    if (part) {
      const c = model.columns[part.dataset.col];
      choose(Number(part.dataset.col), Number(part.dataset.w));
      say(describeColumn(c) + '.');
    } else if (marker) {
      const c = model.columns[marker.dataset.col];
      host.revealLine?.(c.line);
      say(`${c.label}, line ${c.line}. Locked: change it in the text.`);
    } else {
      cursor = { x: Math.min(p.col, model.columns.length), w: p.w };
      choose(-1);
    }
  });

  // ---- keyboard ---------------------------------------------------------------------------------
  function sayCursor() {
    const c = model.columns[cursor.x];
    const where = `${wireName(cursor.w)}, `;
    if (armed || moving) {
      const { gap } = atCursor();
      const n = model.columns.length;
      return say(`${where}${gap === null ? 'same place in time' : gap >= n ? 'at the end' : `${moving && cursor.x > moving.col ? 'after' : 'before'} column ${cursor.x + 1}`}${gap !== null && !gapOk(model, gap) ? ', not allowed here' : ''}`);
    }
    if (!c) return say(`${where}end of the circuit, empty`);
    const here = !c.targets ? `${c.label} marker` : [...c.controls, ...c.targets].includes(cursor.w) ? describeColumn(c) : 'empty';
    say(`${where}column ${cursor.x + 1}: ${here}`);
  }
  const on = (c, w) => c?.targets && [...c.controls, ...c.targets].includes(w);

  function scrollToCursor() {
    const left = cursor.x * WIDE, lab = labels.offsetWidth;
    if (left < view.scrollLeft) view.scrollLeft = left;
    else if (left + WIDE + lab > view.scrollLeft + view.clientWidth) view.scrollLeft = left + WIDE + lab - view.clientWidth;
    const top = middle(cursor.w) - HIGH / 2;
    if (top < view.scrollTop) view.scrollTop = top;
    else if (top + HIGH > view.scrollTop + view.clientHeight) view.scrollTop = top + HIGH - view.clientHeight;
  }

  box.addEventListener('keydown', (e) => {
    if (dialog.open) return;
    keys = true;
    const mod = e.ctrlKey || e.metaKey;
    const key = e.key.toLowerCase();
    const typing = e.target.matches('input:not([type=range]), textarea');
    if (mod && !typing && (key === 'z' || key === 'y')) {
      e.preventDefault();
      travel(key === 'y' || e.shiftKey ? 1 : -1);
      return;
    }
    if (e.key === 'Escape' && (cancel() || (selected && !typing))) {
      e.preventDefault();
      if (selected) { choose(-1); say('Selection cleared.'); }
      return;
    }
    if (e.target !== view && !e.target.closest('.cb-part')) return;
    if (e.target !== view) view.focus({ preventScroll: true });
    if (mod && key === 'd') { e.preventDefault(); act('duplicate'); return; }
    if (mod || e.altKey || !model) return;
    if (e.key === '/') { e.preventDefault(); search.focus(); return; }
    if (e.key.startsWith('Arrow') || e.key === 'Home' || e.key === 'End') {
      e.preventDefault();
      const n = model.columns.length;
      cursor = {
        x: e.key === 'Home' ? 0 : e.key === 'End' ? n : Math.max(0, Math.min(n, cursor.x + (e.key === 'ArrowRight') - (e.key === 'ArrowLeft'))),
        w: Math.max(0, Math.min(wires() - 1, cursor.w + (e.key === 'ArrowDown') - (e.key === 'ArrowUp'))),
      };
      if (!armed && !moving) {
        const c = model.columns[cursor.x];
        if (on(c, cursor.w)) choose(cursor.x, cursor.w);
        else choose(-1);
      }
      scrollToCursor();
      keyPreview();
      sayCursor();
      return;
    }
    if (!editable()) return;
    if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault();
      if (armed) { put(cursor.x, cursor.w); return; }
      if (moving) { drop(atCursor()); return; }
      const c = model.columns[cursor.x];
      if (!on(c, cursor.w)) return say('Nothing here. Type a gate letter or press / to find a gate.');
      choose(cursor.x, cursor.w);
      if (pickUp(cursor.x, selected)) { say(`${describeColumn(c)} picked up: arrows move it, Enter puts it down, Escape cancels.`); controls(); keyPreview(); }
    } else if (e.key === 'Delete' || e.key === 'Backspace') {
      e.preventDefault();
      act('delete');
    } else if (/^[hxyzstm]$/.test(key)) {
      e.preventDefault();
      const entry = entryNamed(key === 'm' ? 'MEASURE' : key.toUpperCase());
      if (entry && armed?.entry.name !== entry.name) arm(entry);
    }
  });
  view.addEventListener('focus', () => {
    if (!view.matches(':focus-visible')) return;
    keys = true;
    keyPreview();
    if (model) sayCursor();
  });
  view.addEventListener('blur', () => preview());

  // ---- the matrix dialog ------------------------------------------------------------------------
  function matrixGrid() {
    const d = Number(sizeSel.value);
    const old = new Map([...grid.children].map((i) => [i.dataset.at, i.value]));
    grid.style.gridTemplateColumns = `repeat(${d}, minmax(3.6rem, 1fr))`;
    grid.replaceChildren(...Array.from({ length: d * d }, (_, k) => {
      const r = Math.floor(k / d), c = k % d;
      const input = el('input', { type: 'text', maxLength: 200, spellcheck: false, autocapitalize: 'off', 'aria-label': `row ${r + 1}, column ${c + 1}` });
      input.dataset.at = `${r},${c}`;
      input.value = old.get(input.dataset.at) ?? (r === c ? '1' : '0');
      return input;
    }));
  }
  sizeSel.onchange = matrixGrid;
  matrixB.onclick = () => {
    cancel();
    dialogError.textContent = '';
    nameInput.value = '';
    grid.replaceChildren();
    matrixGrid();
    dialog.showModal();
    nameInput.focus();
  };
  cancelB.onclick = () => dialog.close();
  dialog.addEventListener('keydown', (e) => { if (e.key === 'Enter' && e.target.matches('input')) { e.preventDefault(); addB.onclick(); } });
  addB.onclick = async () => {
    const d = Number(sizeSel.value);
    const values = [...grid.children].map((i) => i.value);
    const rows = Array.from({ length: d }, (_, r) => values.slice(r * d, (r + 1) * d));
    const name = nameInput.value.trim();
    dialogError.textContent = '';
    if (await apply({ op: 'matrix', name, rows })) {
      dialog.close();
      search.value = '';
      arm(entryNamed(name));
    } else dialogError.textContent = said.textContent;
  };

  (async () => {
    palette = await host.palette();
    if (dead) return;
    await refresh('load');
  })();

  return {
    /** The text changed (typed, loaded): read it again. */
    refresh: () => refresh('typed'),
    /** Another circuit altogether: forget the history, the selection and the slider. */
    reset() {
      history = []; pos = -1; wrote = false; modelText = null; extra = 0; at = null; selected = armed = moving = null; model = null; broken = null; cursor = { x: 0, w: 0 };
      endDrag();
      view.scrollLeft = view.scrollTop = 0;
      return refresh('load');
    },
    /** Marks the gates of the editor's line (1-based; null for none). */
    highlightLine(line) {
      if (line === cursorLine) return;
      cursorLine = line;
      // only the marks change, so that a moving cursor does not rebuild the diagram
      track.querySelectorAll('.cb-col').forEach((g, i) => g.classList.toggle('cb-here', model?.columns[i].line === line));
    },
    undo: () => travel(-1),
    redo: () => travel(1),
    /** Whether the editor's own undo can no longer be trusted: the text has been set from here. */
    ownsUndo: () => wrote,
    /** With the slider short of the end, asks the host for those results again. */
    rerun() {
      if (at === null) return false;
      host.showStep?.(at);
      return true;
    },
    destroy() {
      dead = true;
      endDrag();
      document.removeEventListener('pointermove', move);
      document.removeEventListener('pointerup', up);
      document.removeEventListener('pointercancel', lost);
      box.remove();
    },
  };
}
