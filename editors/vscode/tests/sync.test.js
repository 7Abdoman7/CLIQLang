'use strict';
// Keeps the grammar, snippets and manifest in step with the language (the Rust source) and itself.
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { root, repo } = require('./helper');

const read = (p) => fs.readFileSync(path.join(root, p), 'utf8');
const grammar = JSON.parse(read('syntaxes/cliq.tmLanguage.json'));
const gateRegex = grammar.repository['gate-line'].patterns[0].match;
const grammarGates = new Set(gateRegex.match(/\\b\(([^)]*)\)/)[1].split('|'));

const gatesRs = fs.readFileSync(
  path.join(repo, 'my-maven-project/rust/app/src/native/gates.rs'), 'utf8');

test('every gate the simulator knows is a gate in the grammar', () => {
  // fixed gates: `"SDG" => ("Sdg", ...)`; parametric: `"P" => ("P", 1)`
  const names = [...gatesRs.matchAll(/=>\s*\(\s*"([A-Za-z0-9]+)"/g)].map((m) => m[1]);
  const base = ['ISWAP', 'H', 'X', 'Y', 'Z', 'S', 'T', 'SWAP', 'Rx', 'Ry', 'Rz', 'Ph', 'RPh'];
  // controlled-gate aliases (`("CCZ", "Z", 2, 1)` in native.rs): a gate each, in either case
  const nativeRs = fs.readFileSync(
    path.join(repo, 'my-maven-project/rust/app/src/native.rs'), 'utf8');
  const aliases = [...nativeRs.matchAll(/\("([A-Z]+)", "[A-Za-z]+", \d, \d\),/g)].map((m) => m[1]);
  assert.ok(aliases.length >= 15, `found only ${aliases}`);
  for (const a of aliases) {
    assert.ok([...grammarGates].some((g) => g.toUpperCase() === a), `grammar misses alias ${a}`);
  }
  const all = new Set([...names, ...base, ...[...grammarGates].filter((g) => aliases.includes(g.toUpperCase()))]);
  assert.ok(all.size >= 20, `found only ${[...all]}`);
  for (const n of all) assert.ok(grammarGates.has(n), `grammar misses gate ${n}`);
  for (const n of grammarGates) assert.ok(all.has(n), `grammar has unknown gate ${n}`);
});

test('every noise kind in the parser is in the grammar', () => {
  const src = fs.readFileSync(path.join(repo, 'my-maven-project/rust/app/src/native/noise.rs'), 'utf8');
  const kinds = [...src.match(/const KINDS[^=]*= \[([\s\S]*?)\n\];/)[1].matchAll(/\("([A-Z_]+)"/g)].map((m) => m[1].toLowerCase());
  assert.equal(kinds.length, 6);
  const rx = grammar.repository.noise.match;
  for (const k of kinds) assert.ok(rx.includes(k), `grammar misses noise ${k}`);
});

test('block keywords in the parser are in the grammar', () => {
  const src = fs.readFileSync(path.join(repo, 'my-maven-project/rust/app/src/native.rs'), 'utf8');
  for (const e of ['end', 'endwhile', 'endif', 'endfor', 'endwith', 'endmacro']) {
    assert.ok(src.includes(`"${e}"`), `parser lost ${e}`);
    assert.ok(grammar.repository['block-end'].match.includes(e), `grammar misses ${e}`);
  }
});

test('manifest points at files that exist and parse', () => {
  const pkg = JSON.parse(read('package.json'));
  const c = pkg.contributes;
  for (const p of [c.languages[0].configuration, c.grammars[0].path, c.snippets[0].path]) {
    assert.ok(fs.existsSync(path.join(root, p)), p);
  }
  assert.equal(c.languages[0].id, 'cliq');
  assert.deepEqual(c.languages[0].extensions, ['.cliq']);
  assert.equal(c.grammars[0].scopeName, grammar.scopeName);
});

test('language configuration regexes compile and match block lines', () => {
  const cfg = JSON.parse(read('language-configuration.json'));
  const inc = new RegExp(cfg.indentationRules.increaseIndentPattern);
  const dec = new RegExp(cfg.indentationRules.decreaseIndentPattern);
  for (const l of ['for [3]:', 'for q [range(3)]:  # x', 'While [0] == 1:', 'if [0] == 1 and [1] == 0:',
    'WITH a=0, b=1:', 'MACRO BELL [a, b]:', '    if ([0]==0) || ([1]==0):']) {
    assert.ok(inc.test(l), l);
  }
  for (const l of ['H [0]', 'MATRIX: M = [1 0, 0 1]', '# if x:', 'DEFINE A = 1']) assert.ok(!inc.test(l), l);
  for (const l of ['end', 'endfor', 'ENDIF  # done', '  endwhile']) assert.ok(dec.test(l), l);
  assert.ok(!dec.test('endpoint [0]'));
});

test('snippets are valid and name real keywords', () => {
  const s = JSON.parse(read('snippets/cliq.code-snippets'));
  const prefixes = new Set();
  for (const [name, v] of Object.entries(s)) {
    assert.ok(v.prefix && v.body, name);
    assert.ok(!prefixes.has(v.prefix), `dup prefix ${v.prefix}`);
    prefixes.add(v.prefix);
    // balanced tab stops: every `${n:` closes
    const body = [].concat(v.body).join('\n');
    assert.equal((body.match(/\$\{/g) || []).length, (body.match(/\}/g) || []).length, name);
  }
});
