'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { root } = require('./helper');
const { pageHtml, tooOld, stepOf, outcomes, runArgs, besideFile } = require('../src/builderHelpers');

const read = (p) => fs.readFileSync(path.join(root, p), 'utf8');

test('the panel allows only its own files', () => {
  const html = pageHtml({ csp: 'vscode-resource:', script: 'main.js', styles: ['a.css'] });
  assert.match(html, /default-src 'none'; style-src vscode-resource:; script-src vscode-resource:;/);
  assert.doesNotMatch(html, /unsafe|<style|<script(?![^>]*src=)|\son\w+=|style=/);
});

test('no circuit text goes into the page as HTML', () => {
  for (const f of ['src/webview/main.js', '../playground/web/builder.js']) {
    assert.doesNotMatch(read(f), /\.(inner|outer)HTML|insertAdjacentHTML|\beval\(|new Function/, f);
  }
});

test('the builder is copied from the playground when the extension is built, and packaged', () => {
  const pkg = JSON.parse(read('package.json'));
  assert.ok(pkg.scripts.build.includes('scripts/build-webview.js'));
  const script = read('scripts/build-webview.js');
  for (const f of ['builder.js', 'builder.css']) {
    assert.ok(script.includes(`'playground', 'web', '${f}'`), f);
    assert.ok(fs.existsSync(path.join(root, '..', 'playground', 'web', f)), `${f} exists`);
    assert.ok(!fs.existsSync(path.join(root, 'src', 'webview', f)), `there is no second copy of ${f}`);
  }
  assert.ok(read('.vscodeignore').split('\n').includes('!dist/webview/**'));
});

test('an older cliq is told apart from other failures', () => {
  assert.equal(tooOld({ code: -32601 }), true);
  assert.equal(tooOld({ code: -32602 }), false);
  assert.equal(tooOld(new Error('x')), false);
});

test('the slider stands at a step the diagram accepts', () => {
  const d = { insert_at: [0, 1, 3], steps: 3 };
  assert.equal(stepOf(null, d), null);
  assert.equal(stepOf(2, d), 1);
  assert.equal(stepOf(3, d), null);
  assert.equal(stepOf(0, d), 0);
});

test('the outcomes list the likeliest basis states', () => {
  const r = outcomes({ qubits: 2, probabilities: [0.25, 0, 0, 0.75], measured: { 0: 1 }, bit_order: 'q0_leftmost' });
  assert.deepEqual(r.rows, [{ bits: '11', p: 0.75 }, { bits: '00', p: 0.25 }]);
  assert.equal(r.total, 2);
  assert.deepEqual(r.measured, ['q0 = 1']);
  assert.equal(outcomes({ qubits: 5, probabilities: Array(32).fill(1 / 32) }).rows.length, 16);
});

test('the bit order is named from what cliq --json prints', () => {
  const order = (bit_order) => outcomes({ qubits: 1, probabilities: [1, 0], bit_order }).order;
  assert.equal(order('q0_leftmost'), 'q0 is the leftmost bit');
  assert.equal(order('qiskit'), 'q0 is the rightmost bit');
});

test('every run of the panel has the same seed, unless the settings give one', () => {
  assert.deepEqual(runArgs('f', []), ['f', '--json', '--seed', '1']);
  assert.deepEqual(runArgs('f', ['--seed', '7']), ['f', '--json', '--seed', '7']);
});

test('the panel passes only simulator options of the settings', () => {
  const passed = (extra) => runArgs('f', extra).slice(2);
  const seeded = ['--seed', '1'];
  assert.deepEqual(passed(['--device', '--seed', '--device', 'ionq:qpu.forte-1', '--yes']), seeded);
  assert.deepEqual(passed(['--seed', '--device=ionq:qpu.forte-1', '-y', '--yes=1']), seeded);
  assert.deepEqual(passed(['--backend', 'hardware:ibm:ibm_fez', '--backend=hardware:ionq:simulator']), seeded);
  assert.deepEqual(passed(['run', '--shots', '5', '--qasm', '--vqe', 'other.cliq']), seeded);
  assert.deepEqual(passed(['--bond-dim', '--yes', '--cutoff', '2', '--bit-order', '--device', '--seed']), seeded);
  assert.deepEqual(passed('--yes'), seeded);
  assert.deepEqual(passed([7, null]), seeded);
  const good = ['--bit-order', 'q0-right', '--qiskit-order', '--backend=mps', '--bond-dim', '16', '--cutoff', '1e-9', '--density'];
  assert.deepEqual(passed(good), [...seeded, ...good]);
  assert.deepEqual(passed(['--seed=7']), ['--seed=7']);
});

test('the copy the panel runs still finds its noise files', () => {
  const folder = path.resolve('circuits');
  assert.equal(
    besideFile('NOISE FROM "dev.noise"  # a file\nH [0]\n', folder),
    `NOISE FROM "${path.join(folder, 'dev.noise')}"  # a file\nH [0]\n`,
  );
});
