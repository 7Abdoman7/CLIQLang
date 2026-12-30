'use strict';
// Runs inside VS Code's extension host (no mocha: a tiny runner is enough).
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vscode = require('vscode');

const dir = process.env.CLIQ_TEST_DIR;
const cliq = process.env.CLIQ_BIN;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function until(fn, what, ms = 20000) {
  const end = Date.now() + ms;
  for (;;) {
    const v = await fn();
    if (v) return v;
    if (Date.now() > end) throw new Error(`timed out waiting for ${what}`);
    await sleep(100);
  }
}

const tests = [];
const test = (name, fn) => tests.push([name, fn]);

const ext = () => vscode.extensions.getExtension('7Abdoman7.cliq-lang');
const open = async (name) => {
  const doc = await vscode.workspace.openTextDocument(path.join(dir, name));
  await vscode.window.showTextDocument(doc);
  return doc;
};

test('the extension is found and activates on a .cliq file', async () => {
  assert.ok(ext(), 'extension 7Abdoman7.cliq-lang is installed');
  const doc = await open('bell.cliq');
  assert.equal(doc.languageId, 'cliq');
  await ext().activate();
  assert.ok(ext().isActive);
});

test('every contributed command is registered', async () => {
  const all = await vscode.commands.getCommands(true);
  for (const c of ext().packageJSON.contributes.commands) {
    assert.ok(all.includes(c.command), `${c.command} registered`);
  }
});

test('the run commands open a CLIQ terminal and type the command line', async () => {
  await open('bell.cliq');
  await vscode.commands.executeCommand('cliq.runFile');
  const t = await until(() => vscode.window.terminals.find((x) => x.name === 'CLIQ'), 'the CLIQ terminal');
  assert.ok(t);
});

test('Run File and Check Exercise hand over the file name unchanged', async () => {
  if (process.platform === 'win32') return 'skipped (needs a POSIX script)';
  const setting = vscode.workspace.getConfiguration('cliq.server');
  const before = setting.inspect('path').globalValue;
  const log = path.join(dir, 'args.log');
  const program = path.join(dir, 'record args');
  fs.writeFileSync(program, `#!/bin/sh\nfor a in "$@"; do printf '%s\\n' "$a"; done >> "${log}"\n`, { mode: 0o755 });
  await setting.update('enabled', false, vscode.ConfigurationTarget.Global); // the script is no language server
  await setting.update('path', program, vscode.ConfigurationTarget.Global);
  // The test before left the CLIQ prompt open in the terminal; this one needs a shell.
  const closeTerminals = () => {
    for (const t of vscode.window.terminals) t.dispose();
    return until(() => vscode.window.terminals.length === 0, 'the terminals to close');
  };
  await closeTerminals();
  const got = () => (fs.existsSync(log) ? fs.readFileSync(log, 'utf8').split('\n') : []);
  try {
    const odd = "it\u2019s 'my' $HOME & 100%; state.cliq";
    fs.writeFileSync(path.join(dir, odd), 'H [0]\n');
    await open(odd);
    await vscode.commands.executeCommand('cliq.runFile');
    await until(() => got().includes(path.join(dir, odd)), 'the file name in cliq\'s arguments');
    await vscode.commands.executeCommand('cliq.check');
    await until(() => got()[got().lastIndexOf('check') + 1] === path.join(dir, odd) && got().includes('check'), 'cliq check with the file name');

    await closeTerminals();
    const control = 'a\u0015b.cliq';
    fs.writeFileSync(path.join(dir, control), 'H [0]\n');
    await open(control);
    await vscode.commands.executeCommand('cliq.runFile');
    await sleep(1000);
    assert.equal(vscode.window.terminals.length, 0, 'nothing is typed for a name with a control character');
  } finally {
    await setting.update('path', before, vscode.ConfigurationTarget.Global);
    await setting.update('enabled', undefined, vscode.ConfigurationTarget.Global);
  }
});

test('a missing cliq program does not break the extension', async () => {
  if (cliq) return 'skipped (a real cliq is configured)';
  await vscode.commands.executeCommand('cliq.restartServer');
  assert.ok(ext().isActive);
  assert.equal(vscode.languages.getDiagnostics().filter(([u]) => u.fsPath.endsWith('.cliq')).length, 0);
});

test('"Show as OpenQASM" opens the circuit as OpenQASM 3', async function () {
  if (!cliq) return 'skipped (set CLIQ_BIN)';
  await vscode.workspace.getConfiguration('cliq.server').update('path', cliq, vscode.ConfigurationTarget.Global);
  await open('bell.cliq');
  await vscode.commands.executeCommand('cliq.exportQasm');
  await until(() => vscode.window.visibleTextEditors.some((e) => /OPENQASM 3/.test(e.document.getText())), 'the OpenQASM text');
});

test('the language server reports a mistake in the file', async () => {
  if (!cliq) return 'skipped (set CLIQ_BIN)';
  await vscode.workspace.getConfiguration('cliq.server').update('path', cliq, vscode.ConfigurationTarget.Global);
  await vscode.commands.executeCommand('cliq.restartServer');
  const doc = await open('broken.cliq');
  const diags = await until(() => {
    const d = vscode.languages.getDiagnostics(doc.uri);
    return d.length ? d : null;
  }, 'diagnostics from cliq lsp');
  assert.ok(diags.some((d) => d.range.start.line === 1), `a diagnostic on line 2: ${JSON.stringify(diags.map((d) => d.message))}`);
  const good = await open('bell.cliq');
  await sleep(500);
  assert.equal(vscode.languages.getDiagnostics(good.uri).length, 0);
});

test('hover documents a gate', async () => {
  if (!cliq) return 'skipped (set CLIQ_BIN)';
  const doc = await open('bell.cliq');
  const hovers = await until(async () => {
    const h = await vscode.commands.executeCommand('vscode.executeHoverProvider', doc.uri, new vscode.Position(0, 0));
    return h && h.length ? h : null;
  }, 'hover text');
  assert.ok(JSON.stringify(hovers).length > 20);
});

test('the circuit builder panel loads, edits the file and is undone by VS Code', async () => {
  if (!cliq) return 'skipped (set CLIQ_BIN)';
  await vscode.commands.executeCommand('workbench.action.closeAllEditors');
  fs.writeFileSync(path.join(dir, 'build.cliq'), '# mine\nH [0]\n');
  const doc = await open('build.cliq');
  const b = await vscode.commands.executeCommand('cliq.openBuilder');
  assert.ok(b, 'a panel');
  // the page ran under its content security policy and asked for the diagram
  await until(() => b.seen.has('describe') && b.seen.has('palette'), 'the page to ask for the diagram');
  const ask = (method, args) => b.handle({ type: 'request', id: 0, method, args });
  assert.equal((await ask('describe')).qubits, 1);
  const before = doc.getText();
  const r = await ask('edit', { text: before, edit: { op: 'insert', gate: 'X', controls: [0], targets: [1] } });
  assert.ok(r.ok, r.error);
  await ask('apply', { before, textEdit: r.edit });
  assert.equal(doc.getText(), r.text);
  assert.ok(doc.getText().startsWith('# mine\nH [0]\n'));
  assert.equal((await ask('edit', { text: before, edit: { op: 'delete', step: 0 } })).ok, false, 'a stale text is refused');
  await b.handle({ type: 'undo' });
  assert.equal(doc.getText(), before);
  await b.handle({ type: 'redo' });
  assert.equal(doc.getText(), r.text);
  b.panel.dispose();
});

async function run() {
  let failed = 0;
  for (const [name, fn] of tests) {
    try {
      const r = await fn();
      console.log(`${r ? 'SKIP' : 'ok  '} - ${name}${r ? ` ${r}` : ''}`);
    } catch (err) {
      failed++;
      console.log(`FAIL - ${name}\n${err.stack}`);
    }
  }
  if (failed) throw new Error(`${failed} integration test(s) failed`);
}

module.exports = { run };
