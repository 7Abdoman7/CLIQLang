import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { load, lineOf, languageOf, hasNoise } from '../web/cliq.js';

const here = path.dirname(fileURLToPath(import.meta.url));
const wasmPath = path.join(here, '../web/cliq.wasm');
const repo = path.join(here, '../../..');

if (!fs.existsSync(wasmPath)) {
  test('cliq.wasm is built (run ./build.sh first)', () => assert.fail(`${wasmPath} missing`));
} else {
  const cliq = await load(fs.readFileSync(wasmPath));

  test('version', () => assert.match(cliq.version(), /^\d+\.\d+\.\d+/));

  test('Bell pair: two equal states, deterministic with a seed', () => {
    const r = cliq.run('H [0]\nX [0] [1]\n', { seed: 7, shots: 1000 });
    assert.equal(r.ok, true);
    assert.equal(r.qubits, 2);
    assert.deepEqual(r.states.map((s) => s.bits).sort(), ['00', '11']);
    for (const s of r.states) assert.ok(Math.abs(s.p - 0.5) < 1e-9);
    const total = Object.values(r.counts).reduce((a, b) => a + b, 0);
    assert.equal(total, 1000);
    assert.deepEqual(Object.keys(r.counts).sort(), ['00', '11']);
    assert.ok(Math.abs(r.counts['00'] - 500) < 100);
    assert.deepEqual(cliq.run('H [0]\nX [0] [1]\n', { seed: 7, shots: 1000 }), r);
  });

  test('the grader passes every solution of the guide book and no starter', () => {
    const files = (dir) => fs.readdirSync(path.join(repo, 'book', dir), { recursive: true }).filter((f) => String(f).endsWith('.cliq'));
    const names = files('solutions');
    assert.ok(names.length >= 33);
    for (const f of names) {
      const r = cliq.check(fs.readFileSync(path.join(repo, 'book/solutions', f), 'utf8'));
      assert.equal(r.passed, true, `${f}: ${r.error ?? r.message}`);
    }
    for (const f of files('exercises')) {
      const r = cliq.check(fs.readFileSync(path.join(repo, 'book/exercises', f), 'utf8'));
      assert.equal(r.passed, false, f);
      assert.ok(r.message && r.hints.length > 0, f);
    }
    assert.match(cliq.check('H [0]\n').error, /exercise/);
  });

  test('measurement outcomes follow the seed', () => {
    const outcomes = new Set();
    for (let seed = 1; seed < 40; seed++) {
      const r = cliq.run('H [0]\nMEASURE [0]\n', { seed });
      assert.equal(r.ok, true);
      outcomes.add(r.measured[0][1]);
    }
    assert.deepEqual([...outcomes].sort(), [0, 1]);
  });

  test('errors carry the line', () => {
    const r = cliq.run('H [0]\nFOO [1]\n');
    assert.equal(r.ok, false);
    assert.match(r.error, /Unknown gate 'FOO'/);
    assert.equal(lineOf(r.error), 2);
    const d = cliq.diagnose('X [0] [0]\n');
    assert.equal(lineOf(d.error), 1);
    assert.deepEqual(cliq.diagnose('H [0]\n'), { error: null, warnings: [] });
  });

  test('knobs and big circuits are refused politely', () => {
    assert.match(cliq.run('Ry(@) [0]\n').error, /knobs/);
    assert.match(cliq.run('H [30]\n').error, /./);
    assert.match(cliq.run('H [23]\n').error, /./);
  });

  test('qasm export', () => {
    const q = cliq.toQasm('H [0]\nX [0] [1]\n');
    assert.match(q.qasm, /OPENQASM 3/);
    assert.ok(cliq.toQasm('FOO [0]').error);
  });

  test('OpenQASM 2 and 3 become the same circuit', () => {
    const v3 = 'OPENQASM 3.0;\ninclude "stdgates.inc";\nbit[2] c;\nqubit[2] q;\nh q[0];\ncx q[0], q[1];\nc[0] = measure q[0];\nc[1] = measure q[1];\n';
    const v2 = 'OPENQASM 2.0;\ninclude "qelib1.inc";\nqreg q[2];\ncreg c[2];\nh q[0];\ncx q[0],q[1];\nmeasure q -> c;\n';
    for (const src of [v3, v2]) {
      assert.equal(languageOf(src), 'qasm');
      const { cliq: code } = cliq.fromQasm(src);
      const r = cliq.run(code, { seed: 3, shots: 1000 });
      assert.equal(r.ok, true, r.error);
      assert.deepEqual(Object.keys(r.counts).sort(), ['00', '11']);
    }
    assert.equal(lineOf(cliq.fromQasm('OPENQASM 3.0;\nqubit[1] q;\nnope q[0];\n').error), 3);
  });

  test('two lists on a one-list gate: the error shows how to write it', () => {
    assert.match(cliq.diagnose('CX [0] [1]\n').error, /CX \[0,1\].*X \[0\] \[1\]/);
    assert.match(cliq.diagnose('CRz(pi/2) [0] [1]\n').error, /CRz\(pi\/2\) \[0,1\]/);
    assert.doesNotMatch(cliq.diagnose('CX [] [1]\n').error, /one list/);
  });

  test('unicode and odd input never crash the module', () => {
    for (const s of ['', 'é\u{1f600}', '# é\nH [0]', 'H [', '\0', 'x'.repeat(100000)]) {
      const r = cliq.run(s);
      assert.equal(typeof r.ok, 'boolean');
    }
  });

  test('every example circuit agrees with the native CLI parser rules', () => {
    const dir = path.join(repo, 'docs/examples');
    const files = fs.readdirSync(dir).filter((f) => f.endsWith('.cliq'));
    assert.ok(files.length >= 25);
    let ran = 0;
    for (const f of files) {
      const src = fs.readFileSync(path.join(dir, f), 'utf8');
      const r = cliq.run(src, { seed: 3, shots: 10 });
      // VQE knobs do not run, and the browser has no noise files to import
      if (src.includes('@') || /^NOISE FROM/m.test(src)) {
        assert.equal(r.ok, false, f);
        continue;
      }
      assert.equal(r.ok, true, `${f}: ${r.error}`);
      const sum = r.states.reduce((a, s) => a + s.p, 0);
      if (r.states_total <= 64) assert.ok(Math.abs(sum - 1) < 1e-9, `${f}: ${sum}`);
      ran++;
    }
    assert.ok(ran >= 20);
  });

  test('Grover finds 11 on qubits 0 and 1', () => {
    const src = fs.readFileSync(path.join(repo, 'docs/examples/24-grover.cliq'), 'utf8');
    const r = cliq.run(src, { seed: 1 });
    assert.equal(r.ok, true);
    const p11 = r.states.filter((s) => s.bits.startsWith('11')).reduce((a, s) => a + s.p, 0);
    assert.ok(Math.abs(p11 - 1) < 1e-9, `p(11) = ${p11}`);
  });

  const native = process.env.CLIQ_BIN ||
    path.join(repo, 'my-maven-project/rust/app/target/release/cliq');
  test('wasm and native cliq give the same probabilities on every example', { skip: !fs.existsSync(native) && 'native cliq not built' }, async () => {
    const { execFileSync } = await import('node:child_process');
    const dir = path.join(repo, 'docs/examples');
    let n = 0;
    for (const f of fs.readdirSync(dir).filter((f) => f.endsWith('.cliq'))) {
      const file = path.join(dir, f);
      const src = fs.readFileSync(file, 'utf8');
      if (src.includes('@') || /^NOISE FROM/m.test(src)) continue;
      const seed = 11;
      const j = JSON.parse(execFileSync(native, [file, '--json', '--seed', String(seed)], { input: '', encoding: 'utf8' }));
      const r = cliq.run(src, { seed });
      assert.equal(r.ok, true, f);
      assert.equal(r.qubits, j.qubits, f);
      const want = new Map();
      j.probabilities.forEach((p, i) => { if (p > 1e-12) want.set(i, p); });
      assert.equal(r.states_total, want.size, f);
      for (const s of r.states) {
        const p = want.get(parseInt(s.bits, 2));
        assert.ok(p !== undefined && Math.abs(p - s.p) < 1e-9, `${f} ${s.bits}`);
      }
      n++;
    }
    assert.ok(n >= 20, `compared ${n}`);
  });

  test('the noise report stops at 14 qubits: it would freeze the page', () => {
    assert.match(cliq.noiseReport('NOISE MEAS_ERROR = 0.1\nX [] [14]\n').error, /up to 14 qubits.*has 15.*cliq noise FILE/);
    assert.equal(cliq.noiseReport('NOISE MEAS_ERROR = 0.1\nX [] [13]\n').qubits, 14);
  });

  test('mitigation: a value with noise taken back out, and what it refuses', () => {
    const r = cliq.mitigate('NOISE MEAS_ERROR = 0.2\nX [] [0]\n', 'Z0', { method: 'readout', seed: 1 });
    const o = r.observables[0];
    // read wrong 20% of the time: <Z> = -0.6 raw, -1 once inverted
    assert.ok(Math.abs(o.raw + 0.6) < 0.06 && Math.abs(o.mitigated + 1) < 0.08, JSON.stringify(o));
    assert.equal(cliq.mitigate('NOISE DEP = 0.1\nX [] [0]\n', 'Z0', { method: 'zne' }).observables[0].scales.length, 3);
    assert.match(cliq.mitigate('X [] [0]\n', 'Z0').error, /has none/);
    assert.match(cliq.mitigate('NOISE DEP = 0.1\nX [] [9]\n', 'Z0').error, /up to 9 qubits/);
  });

  test('the noise report: by hand, with a chip, and without noise', () => {
    // P(1) = 0.9 after the flip
    const r = cliq.noiseReport('NOISE BITFLIP = 0.1\nX [] [0]\n');
    assert.ok(Math.abs(r.hellinger_fidelity - 0.9) < 1e-7, JSON.stringify(r));
    assert.equal(r.sources[0].source, 'NOISE BITFLIP');
    const chip = cliq.noiseReport('NOISE FROM ibm_fez\nH [] [0]\nX [0] [1]\n');
    assert.equal(chip.chip.date, '2025-02-26');
    assert.match(cliq.noiseReport('H [] [0]\n').error, /no noise/);
    assert.ok(hasNoise('noise dep = 0.1') && hasNoise('NOISE FROM ibm_fez') && !hasNoise('# NOISE DEP = 1\nH [0]'));
  });
}

test('the language of a pasted text', () => {
  const dir = path.join(repo, 'docs/examples');
  for (const f of fs.readdirSync(dir).filter((f) => f.endsWith('.cliq'))) {
    assert.equal(languageOf(fs.readFileSync(path.join(dir, f), 'utf8')), 'cliq', f);
  }
  assert.equal(languageOf('// from Qiskit\nOPENQASM 3.0;\n'), 'qasm');
  assert.equal(languageOf('/* a\n b */ qreg q[2];'), 'qasm');
  assert.equal(languageOf('from qiskit import QuantumCircuit\nqc = QuantumCircuit(2)\n'), 'python');
  assert.equal(languageOf(''), 'cliq');
});

const examples = path.join(here, '../web/examples.json');
test('every example in the list runs in the browser', { skip: !fs.existsSync(examples) && 'run ./build.sh first' }, () => {
  const list = JSON.parse(fs.readFileSync(examples, 'utf8'));
  assert.ok(list.length >= 25);
  for (const [name, src] of list) assert.ok(!src.includes('@'), name);
});
