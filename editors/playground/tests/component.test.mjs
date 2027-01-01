// The component itself, on a stand-in for the few parts of the DOM it uses, with the real core.
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import { load } from '../web/cliq.js';
import { createBuilder } from '../web/builder.js';

class Node {
  constructor(tag) {
    Object.assign(this, { tagName: tag, className: '', children: [], parent: null, style: {}, dataset: {}, attrs: {}, listeners: {}, value: '', textContent: '' });
    this.classList = {
      toggle: (c, on) => { const s = new Set(this.className.split(' ')); if (on ?? !s.has(c)) s.add(c); else s.delete(c); this.className = [...s].join(' '); },
      add: (c) => this.classList.toggle(c, true),
    };
  }
  append(...nodes) { for (const n of nodes) { if (n instanceof Node) n.parent = this; this.children.push(n); } }
  replaceChildren(...nodes) { this.children = []; this.append(...nodes); }
  setAttribute(k, v) { this.attrs[k] = v; }
  addEventListener(type, fn) { (this.listeners[type] ??= []).push(fn); }
  removeEventListener() {}
  matches(selector) { return selector.split(', ').some((s) => s.startsWith('.') && this.className.split(' ').includes(s.slice(1))); }
  closest(selector) { return this.matches(selector) ? this : this.parent?.closest(selector) ?? null; }
  all() { return this.children.filter((c) => c instanceof Node).flatMap((c) => [c, ...c.all()]); }
  querySelectorAll(s) { return this.all().filter((n) => n.matches(s)); }
  querySelector(s) { return this.querySelectorAll(s)[0] ?? null; }
  contains(n) { return n === this || this.all().includes(n); }
  getBoundingClientRect() { return { left: 0, top: 0, right: 0, bottom: 0 }; }
  focus() {}
  remove() {}
}
globalThis.document = { createElement: (t) => new Node(t), createElementNS: (_, t) => new Node(t), activeElement: null, addEventListener() {}, removeEventListener() {} };

const cliq = await load(fs.readFileSync(new URL('../web/cliq.wasm', import.meta.url)));
const settle = () => new Promise((r) => setTimeout(r, 5));

async function open(text) {
  const root = new Node('div');
  const state = { text, steps: [], line: null };
  const b = createBuilder(root, {
    getText: () => state.text,
    setText: (t) => { state.text = t; },
    describe: cliq.diagram,
    edit: cliq.diagramEdit,
    palette: cliq.palette,
    revealLine: (l) => { state.line = l; },
    showStep: (at) => state.steps.push(at),
  });
  await settle();
  const named = (label) => root.all().find((n) => n.tagName === 'button' && n.textContent === label);
  const track = root.querySelector('.cb-track');
  return {
    b, state, root,
    press: async (label) => { named(label).onclick(); await settle(); },
    pick: async (col) => {
      const part = track.querySelectorAll('.cb-part').find((p) => p.dataset.col === col);
      for (const fn of track.listeners.click) fn({ target: part, clientX: 0, clientY: 0 });
      await settle();
    },
    slide: (i) => { const s = root.all().find((n) => n.type === 'range'); s.value = i; s.oninput(); },
    type: async (t) => { state.text = t; await b.refresh(); },
  };
}

test('a slider whose step is gone tells the host', async () => {
  const p = await open('H [0]\nX [0] [1]\n');
  p.slide(1);
  await p.pick(1);
  await p.press('Delete');
  assert.equal(p.state.text, 'H [0]\n');
  assert.equal(p.state.steps.at(-1), null);
});

test('an edit with the slider short of the end asks for that step again', async () => {
  const p = await open('H [0]\nX [0]\nZ [0]\n');
  p.slide(1);
  await p.pick(2);
  await p.press('Delete');
  assert.deepEqual(p.state.steps, [1, 1]);
  assert.equal(p.b.rerun(), true);
});

test('typing drops the selection instead of passing it to another gate', async () => {
  const p = await open('H [0]\nX [1]\n');
  await p.pick(0);
  await p.type('Z [0]\nH [0]\nX [1]\n');
  assert.equal(p.state.line, null);
  await p.press('Delete');
  assert.equal(p.state.text, 'Z [0]\nH [0]\nX [1]\n');
});

test('a button pressed before the typing was read changes nothing', async () => {
  const p = await open('H [0]\nX [1]\n');
  await p.pick(0);
  p.state.text = 'Z [0]\nH [0]\nX [1]\n';
  await p.press('Delete');
  assert.equal(p.state.text, 'Z [0]\nH [0]\nX [1]\n');
});

test('after a diagram edit, undo still reaches earlier typing', async () => {
  const p = await open('H [0]\n');
  assert.equal(p.b.ownsUndo(), false);
  await p.type('H [0]\n# a\n');
  await p.pick(0);
  await p.press('Duplicate');
  await p.b.undo();
  assert.equal(p.state.text, 'H [0]\n# a\n');
  assert.equal(p.b.ownsUndo(), true);
  await p.b.undo();
  assert.equal(p.state.text, 'H [0]\n');
});

test('a circuit past the simulator size shows every wire, also after a wider one', async () => {
  const wires = (p) => p.root.all().filter((n) => /\bcb-wire\b/.test(n.attrs.class ?? '')).length;
  const p = await open('H [0]\nX [0] [30]\n');
  assert.equal(wires(p), 31);
  await p.type('H [0]\nX [0] [199]\n');
  assert.equal(wires(p), 200);
  await p.type('H [0]\nX [0] [30]\n');
  assert.equal(wires(p), 31);
  await p.type('H [0]\nX [0] [2]\n');
  assert.equal(wires(p), 3);
});
