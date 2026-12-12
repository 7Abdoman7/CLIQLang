'use strict';
const fs = require('node:fs');
const path = require('node:path');
const { execFileSync } = require('node:child_process');
const vsctm = require('vscode-textmate');
const oniguruma = require('vscode-oniguruma');

const root = path.resolve(__dirname, '..');
const repo = path.resolve(root, '..', '..');

const wasm = fs.readFileSync(path.join(root, 'node_modules/vscode-oniguruma/release/onig.wasm')).buffer;
const onigLib = oniguruma.loadWASM(wasm).then(() => ({
  createOnigScanner: (p) => new oniguruma.OnigScanner(p),
  createOnigString: (s) => new oniguruma.OnigString(s),
}));

const registry = new vsctm.Registry({
  onigLib,
  loadGrammar: async (scope) =>
    scope === 'source.cliq'
      ? vsctm.parseRawGrammar(
          fs.readFileSync(path.join(root, 'syntaxes/cliq.tmLanguage.json'), 'utf8'),
          'cliq.tmLanguage.json')
      : null,
});

let grammarPromise;
const grammar = () => (grammarPromise ??= registry.loadGrammar('source.cliq'));

/** Tokens of every line: [{ line, text, scopes }] (scopes without the leading source.cliq). */
async function tokenize(src) {
  const g = await grammar();
  let state = vsctm.INITIAL;
  const out = [];
  src.split('\n').forEach((text, line) => {
    const r = g.tokenizeLine(text, state);
    for (const t of r.tokens) {
      out.push({ line, text: text.slice(t.startIndex, t.endIndex), scopes: t.scopes.slice(1) });
    }
    state = r.ruleStack;
  });
  return out;
}

/** Scope (last one) of the first token whose text equals `text`. */
const scopeOf = (tokens, text) => tokens.find((t) => t.text === text)?.scopes.at(-1);

/** All tracked .cliq files in the repository (falls back to a directory walk). */
function cliqFiles() {
  try {
    const out = execFileSync('git', ['ls-files', '-z', '*.cliq'], { cwd: repo, encoding: 'utf8', maxBuffer: 1 << 28 });
    return out.split('\0').filter(Boolean).map((p) => path.join(repo, p));
  } catch {
    const found = [];
    const walk = (d) => {
      for (const e of fs.readdirSync(d, { withFileTypes: true })) {
        if (e.name === 'node_modules' || e.name === 'target' || e.name === '.git') continue;
        const p = path.join(d, e.name);
        if (e.isDirectory()) walk(p);
        else if (e.name.endsWith('.cliq')) found.push(p);
      }
    };
    walk(repo);
    return found;
  }
}

module.exports = { root, repo, tokenize, scopeOf, cliqFiles };
