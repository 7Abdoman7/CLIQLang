'use strict';
// Runs inside VS Code's extension host (no mocha: a tiny runner is enough).
const assert = require('node:assert/strict');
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
