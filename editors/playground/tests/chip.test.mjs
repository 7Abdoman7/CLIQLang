// CHIP and MAP in the playground: the edits to the circuit, and CLIQ's mapping through the wasm.
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { load, chipOf, hasMap, setMapLine, setChipLine, moveQubit, mapArg, neighbourInDirection, closest, shapesFor, stepText, labelAt, busyLinks, hasSwapNoise, withoutSwapNoise, isChipFile } from '../web/cliq.js';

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

test('a CHIP file line is recognised, as the browser cannot open it', () => {
  assert.equal(isChipFile(chipOf('CHIP file chips/dev.json # mine\n')), true);
  for (const spec of ['line 4', 'links 0-1', 'ibm_torino', 'file', null]) assert.equal(isChipFile(spec), false, String(spec));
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

  test('under NOISE SWAP the map and the router choice reach the results', () => {
    const noisy = 'CHIP line 3\nMAP 0->0, 1->2\nNOISE SWAP = 0.3\nX [] [0]\nX [0] [1]\n';
    const p11 = (src, opts) => cliq.run(src, { seed: 3, shots: 4000, ...opts }).counts['11'] / 4000;
    assert.ok(Math.abs(p11(noisy) - 0.8) < 0.03);
    assert.ok(Math.abs(p11(noisy, { minimize: 'depth' }) - 0.8) < 0.03);
    assert.equal(p11(setMapLine(noisy, 'MAP 0->0, 1->1')), 1);
    const m = cliq.mapping(noisy);
    assert.ok(Math.abs(m.no_swap_error - 0.7) < 1e-6);
    assert.equal(m.link_noise.length, 2);
    assert.equal(hasSwapNoise(noisy), true);
    assert.equal(cliq.qubits(setChipLine(withoutSwapNoise(noisy), null)).qubits, 2);
  });

  test('a NOISE SWAP line without = is an error, not SWAP noise', () => {
    for (const line of ['NOISE SWAP 0.1', 'NOISE SWAP 0.1 # p = 0.1']) {
      const src = `CHIP line 2\n${line}\nH [0]\n`;
      assert.equal(hasSwapNoise(src), false, line);
      // what app.js passes with "depth" picked
      const r = cliq.run(src, { minimize: hasSwapNoise(src) ? 'depth' : 'swaps' });
      assert.equal(r.ok, false, line);
      assert.match(r.error, /has no '='/);
    }
    assert.equal(hasSwapNoise('noise link 0-1=0.2\n'), true);
  });

  test('SWAP noise written inside a NOISE block counts too', () => {
    const src = 'CHIP line 3\nNOISE {\n  SWAP = 0.3\n}\nX [] [0]\n';
    assert.equal(hasSwapNoise(src), true);
    assert.equal(cliq.qubits(setChipLine(withoutSwapNoise(src), null)).ok !== false, true);
    assert.equal(hasSwapNoise(withoutSwapNoise(src)), false);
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
    const src = 'CHIP line 3\nH [0]\nX [0] [2]\nMEASURE [2]\nif [2] == 1:\n  X [1] [2]\nend\n';
    const m = cliq.mapping(src, { map: '0->0, 1->1, 2->2' });
    const measure = m.steps.find((s) => s.gate === 'MEASURE' && s.swaps.length);
    assert.ok(measure, JSON.stringify(m.steps ?? m));
    assert.match(stepText(measure, m.names), /^measuring q2/);
    assert.equal(m.swaps, m.steps.reduce((n, s) => n + s.swaps.length, 0));
    assert.equal(stepText({ gate: 'UNDO', qubits: [] }, m.names), 'putting qubits back after a block');
  });

  test('past the SWAP budget is an error that says so', () => {
    // the qubits are put back after every if block, so each pass pays the long way again
    const src = 'CHIP line 200\nMAP 0->100, 1->0, 2->199\nfor [1000]:\n  if [0] == 1:\n    X [1] [2]\n  end\nendfor\n';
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

  const many = 'CHIP line 6\nH [0]\nX [0] [5]\nX [1] [4]\nX [2] [3]\nX [0] [3]\nX [5] [1]\nX [4] [2]\nX [0] [4]\nX [5] [2]\nX [1] [3]\n';

  test('minimize and compare reach the wasm, with SWAPs per link', () => {
    const plain = cliq.mapping(many);
    assert.equal(plain.minimize, 'swaps');
    assert.deepEqual(plain.compare, []);
    assert.equal(plain.link_swaps.length, plain.links.length);
    assert.equal(plain.link_swaps.reduce((a, b) => a + b, 0), plain.swaps);
    const deep = cliq.mapping(many, { minimize: 'depth' });
    assert.equal(deep.minimize, 'depth');
    assert.ok(deep.depth_after <= plain.depth_after);
    const { compare } = cliq.mapping(many, { compare: true });
    assert.deepEqual(compare.map((r) => r.router), ['walk', 'look-ahead', 'exact']);
    assert.ok(compare[2].exact && compare[2].used);
    assert.ok(compare[0].swaps > compare[2].swaps);
  });

  test('a chip too big for the exact search says why', () => {
    const m = cliq.mapping(many, { chip: 'ibm_torino', compare: true });
    assert.deepEqual(m.compare.map((r) => r.router), ['walk', 'look-ahead']);
    assert.ok(m.notes.some((n) => n.startsWith('no exact row:')), m.notes.join('; '));
  });

  test('above the simulator size the chip is still mapped, and the run says why there are no results', () => {
    const wide = 'CHIP line 24\nH [0]\nX [0] [23]\n';
    const r = cliq.run(wide);
    assert.equal(r.ok, false);
    assert.match(r.error, /simulates up to 22 qubits and this circuit has 24/);
    assert.equal(cliq.mapping(wide).chip_qubits, 24);
    const src = 'CHIP line 40\nH [0]\nX [0] [30]\n';
    const wider = cliq.mapping(src);
    assert.equal(wider.error, undefined);
    assert.equal(wider.mapping.length, 31);
    // everything that only reads the circuit works; only the run says no
    assert.equal(cliq.diagnose(src).error, null);
    assert.equal(cliq.qubits(src).qubits, 31);
    assert.equal(cliq.diagram(src).qubits, 31);
    assert.match(cliq.toQasm(src).qasm, /^OPENQASM/);
    assert.match(cliq.run(src).error, /this circuit has 31/);
  });

}

test('the links that carry SWAPs, and where their number goes', () => {
  assert.deepEqual(busyLinks([[0, 1], [1, 2], [2, 3]], [1, 0, 4]), [[2, 3, 4], [0, 1, 1]]);
  // the two diagonals of a square cross in the middle, but their numbers do not
  assert.notDeepEqual(labelAt([0, 0], [100, 100]), labelAt([100, 0], [0, 100]));
});
