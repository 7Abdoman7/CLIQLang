import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import { load } from '../web/cliq.js';
import { gapOk, gapStep, gateName, movedWires, paletteEntries, prefixAt } from '../web/builder.js';

const cliq = await load(fs.readFileSync(new URL('../web/cliq.wasm', import.meta.url)));

test('the palette is searched by name and by what a gate does, matrix gates included', () => {
  const list = (words) => paletteEntries(cliq.palette(), [{ name: 'V', qubits: 2, line: 1 }], words).map((e) => e.name);
  assert.equal(list('cnot')[0], 'CX');
  assert.equal(list('toffoli')[0], 'CCX');
  assert.equal(list('h')[0], 'H');
  assert.equal(list('rz')[0], 'Rz');
  assert.deepEqual(list('matrix'), ['V']);
  assert.equal(list('').length, cliq.palette().length + 1);
  assert.equal(gateName({ gate: 'SWAP', controls: 1 }), 'CSWAP');
});

test('every palette entry can be put on empty wires', () => {
  for (const e of cliq.palette()) {
    const wires = Array.from({ length: e.controls + e.targets }, (_, i) => i);
    const edit = { op: 'insert', gate: e.gate, controls: wires.slice(0, e.controls), targets: wires.slice(e.controls) };
    if (e.angles) edit.angle = ['pi/2', 'pi/2,0', 'pi/2,0,0'][e.angles - 1];
    const r = cliq.diagramEdit('', edit);
    assert.equal(r.ok, true, `${gateName(e)}: ${r.error}`);
  }
});

test('gaps inside a loop are not drop places', () => {
  const m = cliq.diagram('H [0]\nfor q [0,1]:\n    X [q]\nend\nZ [0]\n');
  const ok = Array.from({ length: m.columns.length + 1 }, (_, g) => g).filter((g) => gapOk(m, g));
  assert.deepEqual(ok.map((g) => gapStep(m, g)), m.insert_at);
});

test('a moved part trades places with a wire the gate already uses', () => {
  const cx = { controls: [0], targets: [1] };
  assert.deepEqual(movedWires(cx, { role: 'controls', i: 0 }, 1), { controls: [1], targets: [0] });
  assert.deepEqual(movedWires(cx, { role: 'targets', i: 0 }, 2), { controls: [0], targets: [2] });
  assert.deepEqual(cx, { controls: [0], targets: [1] });
});

test('the step slider cuts the text where the core agrees', () => {
  const at = (src, n) => prefixAt(src, cliq.diagram(src), n, cliq.diagram);
  assert.equal(at('H [0]\nX [0] [1]\n', 1), 'H [0]\n');
  assert.equal(at('H [0]\n', 1), 'H [0]\n');
  // a matrix may be defined after its use
  assert.equal(at('Mine [0]\nH [0]\nMATRIX: Mine = [0 1, 1 0]\n', 1), 'Mine [0]\nMATRIX: Mine = [0 1, 1 0]\n');
  const loop = 'H [0]\nfor q [1,2]:\n    X [q]\nend\nZ [0]\n';
  const m = cliq.diagram(loop);
  for (const step of m.insert_at) {
    const cut = at(loop, step);
    assert.equal(cliq.diagram(cut).steps, step);
    assert.equal(cliq.run(cut || 'I [0]\n').ok, true);
  }
});

test('the diagram, an edit and a refusal through WebAssembly', () => {
  const src = 'H [0,1]   # both\n';
  const d = cliq.diagram(src);
  assert.equal(d.qubits, 2);
  assert.equal(d.columns[0].splittable, true);
  const r = cliq.diagramEdit(src, { op: 'delete', step: 0, line: 1, target: 0 });
  assert.equal(r.text, 'H [1]   # both\n');
  assert.equal(cliq.diagramEdit(src, { op: 'insert', gate: 'X', controls: [0], targets: [0] }).ok, false);
  assert.equal(cliq.diagram('FOO [0]\n').line, 1);
});
