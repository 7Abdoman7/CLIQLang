'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const { tokenize, scopeOf, cliqFiles, repo } = require('./helper');

const has = (tokens, text, scope) => {
  const t = tokens.find((x) => x.text === text);
  assert.ok(t, `no token "${text}"`);
  assert.ok(t.scopes.some((s) => s.startsWith(scope)), `"${text}" is ${t.scopes} not ${scope}`);
};

test('gates, lists, numbers', async () => {
  const t = await tokenize('H [0]\nX [0,1] [2]\nRx(pi/2) [3]\nSWAP [] [1,2]');
  has(t, 'H', 'support.function.gate');
  has(t, 'X', 'support.function.gate');
  has(t, 'Rx', 'support.function.gate');
  has(t, 'SWAP', 'support.function.gate');
  has(t, 'pi', 'constant.language');
  has(t, '2', 'constant.numeric');
});

test('comments, also trailing and with keywords inside', async () => {
  const t = await tokenize('# H [0] if while\nH [0]   # trailing for\n');
  assert.ok(t.filter((x) => x.scopes.at(-1) === 'comment.line.number-sign.cliq').length === 2);
  assert.equal(scopeOf(t, 'H'), 'support.function.gate.cliq');
});

test('control flow', async () => {
  const t = await tokenize('for q [range(3)]:\n  H [q]\nendfor\nwhile [0] == 0 and [1] != 1:\n  break\nendwhile\nIf [0] == 1:\nEND');
  has(t, 'for', 'keyword.control.block');
  has(t, 'range', 'support.function.builtin');
  has(t, 'endfor', 'keyword.control.end');
  has(t, 'while', 'keyword.control.block');
  has(t, 'and', 'keyword.operator.logical');
  has(t, '==', 'keyword.operator.comparison');
  has(t, '!=', 'keyword.operator.comparison');
  has(t, 'break', 'keyword.control.loop');
  has(t, 'endwhile', 'keyword.control.end');
  has(t, 'If', 'keyword.control.block');
  has(t, 'END', 'keyword.control.end');
});

test('declarations', async () => {
  const t = await tokenize('DEFINE THETA = pi/2\nNOISE BITFLIP = 0.1\nMATRIX: Half = [1/sqrt(2) 1, 1 -1]\nMACRO BELL [a, b]:\nend\nBELL [b=3, a=2]\nORACLE [0,1] [2] b[01,10]\nMEASURE [0]');
  has(t, 'DEFINE', 'keyword.other.define');
  has(t, 'THETA', 'variable.other.constant');
  has(t, 'NOISE', 'keyword.other.noise');
  has(t, 'BITFLIP', 'support.constant.noise-kind');
  has(t, '0.1', 'constant.numeric');
  has(t, 'MATRIX', 'keyword.other.matrix');
  has(t, 'Half', 'entity.name.function.gate.user');
  has(t, 'sqrt', 'support.function.builtin');
  has(t, 'MACRO', 'keyword.control.macro');
  has(t, 'BELL', 'entity.name.function.macro');
  assert.equal(t.filter((x) => x.text === 'BELL').at(-1).scopes.at(-1), 'entity.name.function.gate.user.cliq');
  assert.ok(t.filter((x) => x.text === 'b' && x.line === 5)[0].scopes.at(-1).startsWith('variable.parameter'));
  has(t, 'ORACLE', 'keyword.other.statement');
  has(t, 'MEASURE', 'keyword.other.statement');
});

test('CHIP and MAP', async () => {
  const t = await tokenize('CHIP grid 2x3  # six\nCHIP links 0-1, 1-2\nCHIP ibm_torino\nMAP 0->2, alice->0\nmap [0]');
  has(t, 'CHIP', 'keyword.other.chip');
  has(t, 'grid', 'support.constant.chip-shape');
  has(t, 'x', 'keyword.operator.link');
  has(t, 'links', 'support.constant.chip-shape');
  has(t, 'ibm_torino', 'support.constant.chip-shape');
  has(t, 'MAP', 'keyword.other.map');
  has(t, '->', 'keyword.operator.mapping');
  has(t, 'alice', 'variable.other');
  assert.equal(t.find((x) => x.line === 4 && x.text === 'map').scopes.at(-1), 'entity.name.function.gate.user.cliq');
});

test('CHIP file NAME', async () => {
  const t = await tokenize('CHIP file chips/ibm_device-2.json  # mine\nH [0]');
  has(t, 'file', 'support.constant.chip-shape');
  has(t, 'chips/ibm_device-2.json', 'string.unquoted.chip-file');
  assert.ok(t.some((x) => x.text.includes('mine') && x.scopes.some((s) => s.startsWith('comment'))));
});

test('NOISE on SWAPs and links', async () => {
  const t = await tokenize('NOISE SWAP = 0.02\nNOISE LINK 0-1 = 0.05  # one link\nnoise link 1-2 = 0.1');
  has(t, 'SWAP', 'support.constant.noise-kind');
  has(t, 'LINK', 'support.constant.noise-kind');
  has(t, 'link', 'support.constant.noise-kind');
  assert.equal(t.filter((x) => x.text === 'NOISE' && x.scopes.at(-1).startsWith('keyword.other.noise')).length, 2);
});

test('VQE knobs', async () => {
  const t = await tokenize('Ry(@) [0]\nRz(@theta) [1]');
  has(t, '@', 'variable.parameter.knob');
  has(t, '@theta', 'variable.parameter.knob');
});

test('lowercase gate name is not highlighted as a gate', async () => {
  const t = await tokenize('h [0]');
  assert.equal(scopeOf(t, 'h'), 'entity.name.function.gate.user.cliq');
});

test('every .cliq file in the repo tokenizes, and each statement starts with a classified token', async () => {
  const files = cliqFiles();
  assert.ok(files.length > 50, `only ${files.length} files found`);
  const bad = [];
  for (const f of files) {
    const src = fs.readFileSync(f, 'utf8');
    const toks = await tokenize(src);
    const lines = src.split('\n');
    const firstOfLine = new Map();
    for (const t of toks) if (t.text.trim() && !firstOfLine.has(t.line)) firstOfLine.set(t.line, t);
    for (const [line, t] of firstOfLine) {
      const trimmed = lines[line].trim();
      if (trimmed.startsWith('#')) {
        if (t.scopes.at(-1) !== 'comment.line.number-sign.cliq') bad.push(`${f}:${line + 1} comment`);
        continue;
      }
      // a statement whose first word is plain source (unclassified) is a miss
      if (t.scopes.length === 0 && /^[A-Za-z_]/.test(trimmed)) bad.push(`${f}:${line + 1} ${trimmed}`);
    }
  }
  // lines that are intentionally unrecognized (error examples, junk) may not be classified
  const allowed = bad.filter((b) => !/errors\/|replay|cases|fixtures/.test(b));
  assert.deepEqual(allowed.slice(0, 20), [], `${allowed.length} unclassified statements (of ${files.length} files)`);
});
