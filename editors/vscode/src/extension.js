'use strict';
const vscode = require('vscode');
const { LanguageClient, TransportKind } = require('vscode-languageclient/node');
const { serverCommand } = require('./server');

let client;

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
      `CLIQ: could not start "${command} lsp" (${err.message}). Highlighting still works; install CLIQ or set "cliq.server.path" for diagnostics, hover and completion.`);
  }
}

function activate(context) {
  start();
  context.subscriptions.push(
    vscode.commands.registerCommand('cliq.restartServer', async () => {
      if (client) await client.stop().catch(() => {});
      client = undefined;
      await start();
    }),
    vscode.workspace.onDidChangeConfiguration((e) => {
      if (e.affectsConfiguration('cliq.server')) vscode.commands.executeCommand('cliq.restartServer');
    }),
  );
}

async function deactivate() {
  if (client) await client.stop().catch(() => {});
}

module.exports = { activate, deactivate };
