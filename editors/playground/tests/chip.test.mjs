// CHIP and MAP in the playground: the edits to the circuit, and CLIQ's mapping through the wasm.
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { load, chipOf, hasMap, setMapLine, setChipLine, moveQubit, mapArg, neighbourInDirection, closest, shapesFor, stepText } from '../web/cliq.js';

const star = 'CHIP line 4\nH [0]\nX [0] [1]\nX [0] [2]\nX [0] [3]\n';
const bad = 'MAP 0->0, 1->1, 2->2, 3->3';

test('the MAP line is the only line that changes', () => {
  const src = `# a star\n  CHIP line 4   # four\n  MAP 0->1, 1->0  # mine\nH [0]\nX [0] [1]\n`;
  assert.equal(setMapLine(src, 'MAP 0->3'), src.replace('MAP 0->1, 1->0', 'MAP 0->3'));
  assert.equal(setMapLine(star, bad), star.replace('CHIP line 4\n', `CHIP line 4\n${bad}\n`));
  assert.equal(setMapLine(setMapLine(star, bad), null), star);
  assert.equal(setMapLine('# hi\nH [0]', 'MAP 0->1'), '# hi\nMAP 0->1\nH [0]');
  // somebody's own gate, or a comment, is not the statement
  const own = 'MAP [0]\n# MAP 0->1\nmap 0->1\nH [0]';
  assert.equal(hasMap(own), false);
  assert.equal(setMapLine(own, null), own);
});

test('the CHIP line: read, replaced, added and taken out', () => {
  assert.equal(chipOf(star), 'line 4');
  assert.equal(chipOf('H [0]\n# CHIP line 4'), null);
  assert.equal(chipOf('CHIP grid 2x3 # six'), 'grid 2x3');
  assert.equal(setChipLine(star, 'ring 6'), star.replace('line 4', 'ring 6'));
  assert.equal(setChipLine('# hi\nH [0]', 'line 2'), '# hi\nCHIP line 2\nH [0]');
  assert.equal(setChipLine(setMapLine(star, bad), null), star.replace('CHIP line 4\n', ''));
});

test('moving, neighbours and shapes', () => {
  assert.deepEqual(moveQubit([0, 1, 2], 0, 2), [2, 1, 0]);
  assert.deepEqual(moveQubit([0, 1], 1, 3), [0, 3]);
  assert.equal(mapArg([2, 0]), '0->2, 1->0');
  const grid = [[0, 0], [1, 0], [0, 1], [1, 1]];
  assert.equal(neighbourInDirection(grid, 0, 'ArrowRight'), 1);
  assert.equal(neighbourInDirection(grid, 0, 'ArrowDown'), 2);
  assert.equal(neighbourInDirection(grid, 3, 'ArrowUp'), 1);
  assert.equal(neighbourInDirection(grid, 0, 'ArrowLeft'), 0);
  assert.equal(closest(grid), 1);
  assert.equal(closest([[0.5, 0.5]]), 1);
  assert.deepEqual(shapesFor(5), ['line 5', 'ring 5', 'grid 2x3', 'star 5', 'full 5']);
});

const wasmPath = path.join(path.dirname(fileURLToPath(import.meta.url)), '../web/cliq.wasm');
if (!fs.existsSync(wasmPath)) {
  test('cliq.wasm is built (run ./build.sh first)', () => assert.fail(`${wasmPath} missing`));
} else {
  const cliq = await load(fs.readFileSync(wasmPath));

  test('a better MAP costs fewer SWAPs, and the results stay the same', () => {
    const worse = cliq.mapping(star, { map: '0->0, 1->1, 2->2, 3->3' });
    const better = cliq.mapping(star);
    assert.equal(better.how, 'suggested');
    assert.ok(better.swaps < worse.swaps, `${better.swaps} < ${worse.swaps}`);
    assert.equal(worse.how, 'yours');
    assert.equal(worse.map_line, bad);
    assert.deepEqual(cliq.run(setMapLine(star, bad), { seed: 3 }).states, cliq.run(star.replace('CHIP line 4\n', ''), { seed: 3 }).states);
  });

  test('a move, the way the page makes it', () => {
    const before = cliq.mapping(setMapLine(star, bad));
    const next = cliq.mapping(star, { map: mapArg(moveQubit(before.mapping, 0, 1)) });
    const after = cliq.mapping(setMapLine(setMapLine(star, bad), next.map_line));
    assert.deepEqual(after.mapping, [1, 0, 2, 3]);
    assert.equal(after.swaps, next.swaps);
  });

  test('every offered shape and bundled chip holds the circuit', () => {
    const bundled = cliq.chips().map(([name]) => name).filter((n) => /^ibm_\w+$/.test(n));
    assert.ok(bundled.includes('ibm_torino'));
    for (const spec of [...shapesFor(4), ...bundled]) {
      const m = cliq.mapping(setChipLine(star, spec));
      assert.equal(m.error, undefined, spec);
      assert.equal(m.positions.length, m.chip_qubits, spec);
      assert.ok(m.positions.flat().every((v) => v >= 0 && v <= 1), spec);
    }
  });

  test('the SWAPs CLIQ adds for MEASURE and if are steps, in words', () => {
    const src = 'CHIP line 3\nH [0]\nX [0] [2]\nMEASURE [0]\nif [0] == 1:\n  X [1] [2]\nend\n';
    const m = cliq.mapping(src, { map: '0->0, 1->1, 2->2' });
    const measure = m.steps.find((s) => s.gate === 'MEASURE' && s.swaps.length);
    assert.ok(measure, JSON.stringify(m.steps ?? m));
    assert.match(stepText(measure, m.names), /^measuring q0/);
    assert.equal(m.swaps, m.steps.reduce((n, s) => n + s.swaps.length, 0));
    assert.equal(stepText({ gate: 'UNDO', qubits: [] }, m.names), 'putting qubits back after a block');
  });

  test('past the SWAP budget is an error that says so', () => {
    // q0 goes back and forth between the two ends of a long line
    const src = 'CHIP line 200\nMAP 0->100, 1->0, 2->199\nfor [1000]:\n  X [0] [1]\n  X [0] [2]\nendfor\n';
    assert.match(cliq.mapping(src).error, /more than 100000 SWAPs/);
  });

  test('after a trap a fresh instance answers', async () => {
    const real = WebAssembly.instantiate;
    WebAssembly.instantiate = async (...a) => {
      const r = await real(...a);
      return { module: r.module, instance: { exports: { ...r.instance.exports, run: () => { throw new WebAssembly.RuntimeError('unreachable'); } } } };
    };
    let fresh;
    try { fresh = await load(fs.readFileSync(wasmPath)); } finally { WebAssembly.instantiate = real; }
    const r = fresh.run('H [0]\n');
    assert.equal(r.ok, false);
    assert.match(r.error, /browser/);
    assert.equal(fresh.run('H [0]\n').ok, true);
  });

  test('mistakes are answers, not crashes', () => {
    assert.match(cliq.mapping('H [0]\n').error, /CHIP/);
    assert.match(cliq.mapping('CHIP line 2\nH [0]\nX [0] [2]\n').error, /line 1.*too small/);
    assert.match(cliq.mapping('CHIP line 100000\nH [0]\n').error, /line 1/);
    assert.equal(cliq.qubits('H [0]\nX [0] [2]\n').qubits, 3);
    assert.equal(cliq.mapping(star, { map: '0->9' }).error !== undefined, true);
  });
}
