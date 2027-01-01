'use strict';
const path = require('node:path');
const { execFile } = require('node:child_process');
const vscode = require('vscode');
const { LanguageClient, TransportKind } = require('vscode-languageclient/node');
const { serverCommand } = require('./server');
const { openBuilder } = require('./builder');
const { commandLine, shellKind, plain, BACKENDS, backendArgs, DEVICES, reportArgs, terminalArgs, MITIGATIONS } = require('./commands');

let client;
let terminal;
let terminalShell;

const walkthroughUrl = 'https://cliqlang.org/#/walkthrough';
const bookUrl = 'https://cliqlang.org/#/learn';

function cliqPath() {
  return vscode.workspace.getConfiguration('cliq.server').get('path') || 'cliq';
}

async function start() {
  const cfg = vscode.workspace.getConfiguration('cliq.server');
  if (!cfg.get('enabled', true)) return;
  const { command, args } = serverCommand({ path: cfg.get('path') });
  const exec = { command, args, transport: TransportKind.stdio };
  client = new LanguageClient(
    'cliq',
    'CLIQ Language Server',
    { run: exec, debug: exec },
    { documentSelector: [{ scheme: 'file', language: 'cliq' }, { scheme: 'untitled', language: 'cliq' }] },
  );
  try {
    await client.start();
  } catch (err) {
    client = undefined;
    vscode.window.showWarningMessage(
      plain(`CLIQ: could not start "${command} lsp" (${err.message}). Highlighting still works; install CLIQ or set "cliq.server.path" for diagnostics, hover and completion.`));
  }
}

/** The saved CLIQ file of the active editor, or undefined (after telling the user). */
async function activeFile() {
  const editor = vscode.window.activeTextEditor;
  const isCircuit = editor && (editor.document.languageId === 'cliq' || /\.(cliq|qasm)$/i.test(editor.document.fileName));
  if (!isCircuit) {
    vscode.window.showInformationMessage('CLIQ: open a .cliq file first.');
    return undefined;
  }
  const doc = editor.document;
  if (doc.isUntitled) {
    vscode.window.showInformationMessage('CLIQ: save the file first, so cliq can read it.');
    return undefined;
  }
  if (doc.isDirty && !(await doc.save())) return undefined;
  return doc.fileName;
}

/** Type `cliq <args>` in the CLIQ terminal (created on demand in the file's folder, reused after). */
function typeInTerminal(file, args) {
  const open = terminal && terminal.exitStatus === undefined;
  // An open terminal keeps its shell when the default one changes.
  const shell = open ? terminalShell : shellKind(vscode.env.shell);
  let line;
  try {
    line = commandLine({ cliq: cliqPath(), args, shell });
  } catch (err) {
    vscode.window.showErrorMessage(plain(`CLIQ: cannot run this file from the terminal: ${err.message}. Rename the file or its folder, or check the CLIQ settings.`));
    return;
  }
  if (!open) {
    terminal = vscode.window.createTerminal({ name: 'CLIQ', cwd: path.dirname(file) });
    terminalShell = shell;
  }
  terminal.show(true);
  terminal.sendText(line);
}

/** Type `cliq <file> <args>`, with the arguments from the settings after them (never `--yes`). */
function runInTerminal(file, args) {
  typeInTerminal(file, [file, ...args, ...terminalArgs(vscode.workspace.getConfiguration('cliq.run').get('extraArgs', []))]);
}

async function runWithBackend() {
  const file = await activeFile();
  if (!file) return;
  const pick = await vscode.window.showQuickPick(
    BACKENDS.map((b) => ({ label: b.label, detail: b.detail, id: b.id, needsShots: b.needsShots })),
    { title: 'CLIQ: run with backend', placeHolder: 'Choose how to simulate this circuit' });
  if (!pick) return;
  let shots;
  if (pick.needsShots) {
    const answer = await vscode.window.showInputBox({
      title: 'Shots', prompt: 'How many shots to sample (0 for none)?', value: '1000',
      validateInput: (v) => (/^\d+$/.test(v.trim()) ? undefined : 'Enter a whole number'),
    });
    if (answer === undefined) return;
    shots = Number(answer) || undefined;
  }
  let bondDim;
  if (pick.id === 'mps') {
    const answer = await vscode.window.showInputBox({
      title: 'Bond dimension', prompt: 'Keep at most this many singular values per cut (empty for the default, 1024)', value: '32',
      validateInput: (v) => (v.trim() === '' || /^[1-9]\d*$/.test(v.trim()) ? undefined : 'Enter a positive whole number'),
    });
    if (answer === undefined) return;
    bondDim = answer.trim() || undefined;
  }
  let observable;
  let method;
  if (pick.id === 'mitigate') {
    observable = await vscode.window.showInputBox({
      title: 'Observable', prompt: 'A Pauli sum, for example Z0 Z1 + 0.5*X0', value: 'Z0',
      validateInput: (v) => (v.trim() !== '' && !/["']/.test(v) ? undefined : 'Write a Pauli sum without quotes'),
    });
    if (observable === undefined) return;
    method = await vscode.window.showQuickPick(MITIGATIONS, { title: 'Mitigation', placeHolder: 'readout: invert readout errors; zne: extrapolate to zero noise' });
    if (!method) return;
  }
  runInTerminal(file, backendArgs(pick.id, { shots, bondDim, observable, method }));
}

function exportQasm() {
  return activeFile().then((file) => {
    if (!file) return;
    execFile(cliqPath(), [file, '--to-qasm'], { maxBuffer: 1 << 26 }, async (err, stdout, stderr) => {
      if (err) {
        vscode.window.showErrorMessage(plain(`CLIQ: could not export OpenQASM: ${(stderr || err.message).trim().split('\n')[0]}`));
        return;
      }
      const doc = await vscode.workspace.openTextDocument({ content: stdout, language: 'plaintext' });
      await vscode.window.showTextDocument(doc, vscode.ViewColumn.Beside);
    });
  });
}

/** Runs a read-only `cliq` report (it never submits a job) and shows its output beside the editor. */
function showReport(args, cwd) {
  const env = { ...process.env, CLIQ_COLOR: 'never' };
  return new Promise((resolve) => {
    execFile(cliqPath(), args, { cwd, env, maxBuffer: 1 << 26 }, async (err, stdout, stderr) => {
      const text = `${stdout}${stderr ? `\n${stderr}` : ''}`.trim();
      if (!text) {
        vscode.window.showErrorMessage(plain(`CLIQ: could not run "cliq ${args[0]}" (${err ? err.message : 'no output'}).`));
        return resolve();
      }
      const doc = await vscode.workspace.openTextDocument({ content: text, language: 'plaintext' });
      await vscode.window.showTextDocument(doc, vscode.ViewColumn.Beside, true);
      resolve();
    });
  });
}

async function report(kind) {
  const noFile = kind === 'devices' || kind === 'doctor';
  const file = noFile ? path.dirname(vscode.window.activeTextEditor?.document.fileName || process.cwd()) : await activeFile();
  if (!file) return;
  let device;
  if (kind === 'preflight') {
    const pick = await vscode.window.showQuickPick(
      [...DEVICES.map((d) => ({ label: d.label, detail: d.detail, id: d.id })), { label: 'Another device...', detail: 'type provider:device, for example ibm:ibm_marrakesh', id: '' }],
      { title: 'CLIQ: check for a quantum device', placeHolder: 'Nothing is sent: this is a dry run' });
    if (!pick) return;
    device = pick.id;
    if (!device) {
      device = await vscode.window.showInputBox({ title: 'Device', prompt: 'provider:device (ibm:..., ionq:..., braket:...)', validateInput: (v) => (/^(ibm|ionq|braket):\S+$/.test(v.trim()) ? undefined : 'Write it as provider:device') });
      if (!device) return;
      device = device.trim();
    }
  }
  const cwd = noFile ? file : path.dirname(file);
  await showReport(reportArgs(kind, noFile ? undefined : file, { device }), cwd);
}

function register(context, id, fn) {
  context.subscriptions.push(vscode.commands.registerCommand(id, fn));
}

// Starts and restarts run one after another: stopping a client that is still starting throws.
let serverQueue = Promise.resolve();
function restartServer() {
  serverQueue = serverQueue.then(async () => {
    if (client) await client.stop().catch(() => {});
    client = undefined;
    await start();
  });
  return serverQueue;
}

/** The language client once pending starts are done; undefined when the server is off or failed. */
async function runningClient() {
  await serverQueue;
  return client;
}

function activate(context) {
  restartServer();
  register(context, 'cliq.restartServer', restartServer);
  register(context, 'cliq.runFile', async () => {
    const file = await activeFile();
    if (file) runInTerminal(file, []);
  });
  register(context, 'cliq.runWithBackend', runWithBackend);
  register(context, 'cliq.runVqe', async () => {
    const file = await activeFile();
    if (file) runInTerminal(file, ['--vqe']);
  });
  register(context, 'cliq.check', async () => {
    const file = await activeFile();
    // `cliq check` takes the file as its first argument, no flags before it.
    if (file) typeInTerminal(file, ['check', file]);
  });
  register(context, 'cliq.openBuilder', () => openBuilder(context, runningClient, cliqPath));
  register(context, 'cliq.exportQasm', exportQasm);
  register(context, 'cliq.estimate', () => report('estimate'));
  register(context, 'cliq.preflight', () => report('preflight'));
  register(context, 'cliq.devices', () => report('devices'));
  register(context, 'cliq.tokens', () => report('tokens'));
  register(context, 'cliq.explain', () => report('explain'));
  register(context, 'cliq.stats', () => report('stats'));
  register(context, 'cliq.noiseReport', () => report('noise'));
  register(context, 'cliq.doctor', () => report('doctor'));
  register(context, 'cliq.openWalkthrough', () =>
    vscode.commands.executeCommand('workbench.action.openWalkthrough', '7Abdoman7.cliq-lang#cliq.gettingStarted', false));
  register(context, 'cliq.openDocs', () => vscode.env.openExternal(vscode.Uri.parse(walkthroughUrl)));
  register(context, 'cliq.openGuideBook', () => vscode.env.openExternal(vscode.Uri.parse(bookUrl)));
  context.subscriptions.push(
    vscode.workspace.onDidChangeConfiguration((e) => {
      if (e.affectsConfiguration('cliq.server')) vscode.commands.executeCommand('cliq.restartServer');
    }),
    vscode.window.onDidCloseTerminal((t) => { if (t === terminal) terminal = undefined; }),
  );
}

async function deactivate() {
  if (client) await client.stop().catch(() => {});
}

module.exports = { activate, deactivate };
