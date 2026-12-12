'use strict';
// The manifest, the code and the packaged files have to agree.
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { root } = require('./helper');

const pkg = JSON.parse(fs.readFileSync(path.join(root, 'package.json'), 'utf8'));
const source = fs.readFileSync(path.join(root, 'src/extension.js'), 'utf8');
const ignore = fs.readFileSync(path.join(root, '.vscodeignore'), 'utf8').split('\n');
const exists = (p) => fs.existsSync(path.join(root, p));

test('marketplace metadata is complete', () => {
  for (const k of ['name', 'displayName', 'description', 'version', 'publisher', 'license', 'icon', 'repository', 'bugs', 'homepage', 'categories', 'keywords', 'galleryBanner']) {
    assert.ok(pkg[k], `package.json has ${k}`);
  }
  assert.match(pkg.version, /^\d+\.\d+\.\d+$/);
  assert.ok(pkg.keywords.length >= 5);
  assert.ok(exists('README.md') && exists('CHANGELOG.md') && exists('LICENSE'));
});

test('the icon is a square PNG of at least 128 pixels, as the Marketplace requires', () => {
  assert.match(pkg.icon, /\.png$/);
  const b = fs.readFileSync(path.join(root, pkg.icon));
  assert.equal(b.subarray(1, 4).toString(), 'PNG');
  const w = b.readUInt32BE(16), h = b.readUInt32BE(20);
  assert.equal(w, h);
  assert.ok(w >= 128, `icon is ${w}px`);
});

test('the changelog has an entry for the current version', () => {
  const log = fs.readFileSync(path.join(root, 'CHANGELOG.md'), 'utf8');
  assert.ok(log.includes(`## ${pkg.version}`), `CHANGELOG.md mentions ${pkg.version}`);
});

test('every contributed command has a handler, and every handler is contributed', () => {
  const contributed = pkg.contributes.commands.map((c) => c.command).sort();
  const registered = [...source.matchAll(/register\(context, '([\w.]+)'/g)].map((m) => m[1]).sort();
  assert.deepEqual(registered, contributed);
  for (const c of pkg.contributes.commands) {
    assert.ok(c.title && c.category === 'CLIQ', `${c.command} has a title and the CLIQ category`);
  }
});

test('menus, keybindings and walkthrough steps only use contributed commands', () => {
  const known = new Set(pkg.contributes.commands.map((c) => c.command));
  const used = [];
  for (const items of Object.values(pkg.contributes.menus)) used.push(...items.map((i) => i.command));
  used.push(...pkg.contributes.keybindings.map((k) => k.command));
  for (const w of pkg.contributes.walkthroughs) {
    for (const s of w.steps) {
      used.push(...[...s.description.matchAll(/command:([\w.]+)/g)].map((m) => m[1]));
      used.push(...(s.completionEvents || []).map((e) => e.replace('onCommand:', '')));
    }
  }
  for (const c of used) assert.ok(known.has(c), `${c} is contributed`);
});

test('every file the manifest points at exists and is packaged', () => {
  const files = [
    pkg.icon,
    ...pkg.contributes.languages.map((l) => l.configuration),
    ...pkg.contributes.languages.flatMap((l) => (l.icon ? [l.icon.light, l.icon.dark] : [])),
    ...pkg.contributes.grammars.map((g) => g.path),
    ...pkg.contributes.snippets.map((s) => s.path),
    ...pkg.contributes.walkthroughs.flatMap((w) => w.steps.map((s) => s.media.markdown)),
  ].map((p) => p.replace(/^\.\//, ''));
  for (const f of files) {
    assert.ok(exists(f), `${f} exists`);
    const top = f.split('/')[0];
    const kept = ignore.includes(`!${f}`) || ignore.includes(`!${top}/**`);
    assert.ok(kept, `${f} is not excluded by .vscodeignore`);
  }
});

test('the bundle is built from src/extension.js into the packaged file', () => {
  assert.equal(pkg.main, './dist/extension.js');
  assert.ok(pkg.scripts.build.includes('src/extension.js') && pkg.scripts.build.includes('dist/extension.js'));
  assert.equal(pkg.scripts['vscode:prepublish'], 'npm run build');
  assert.ok(ignore.includes('!dist/extension.js'));
});

test('the walkthrough ids are unique and the id used by the command matches', () => {
  const ids = pkg.contributes.walkthroughs.flatMap((w) => [w.id, ...w.steps.map((s) => s.id)]);
  assert.equal(new Set(ids).size, ids.length);
  const m = source.match(/openWalkthrough', '([^']+)'/);
  assert.equal(m[1], `${pkg.publisher}.${pkg.name}#cliq.gettingStarted`);
});

test('runtime dependencies are declared and installed', () => {
  for (const d of Object.keys(pkg.dependencies)) assert.ok(exists(`node_modules/${d}`), `${d} installed`);
  assert.ok(pkg.engines.vscode.startsWith('^'));
});
