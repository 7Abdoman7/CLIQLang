'use strict';
// "CLIQ: Open Circuit Builder": the playground's click and drag builder in a panel beside the editor.
// The text document is the only model. `cliq lsp` describes it and works out each edit; the edit is
// applied as a WorkspaceEdit, so that VS Code's undo knows it. Nothing here reads CLIQ.
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { execFile } = require('node:child_process');
const vscode = require('vscode');
const { LIVE_QUBITS, pageHtml, tooOld, TOO_OLD, stepOf, outcomes, runArgs, besideFile } = require('./builderHelpers');
const { plain } = require('./commands');

/** Open panels by document. */
const panels = new Map();

const range = (r) => new vscode.Range(r.start.line, r.start.character, r.end.line, r.end.character);

/**
 * `client()` gives the running language client (or undefined) once starts and restarts are done.
 * Resolves to the panel's controller, or undefined after telling the user why there is none.
 */
async function openBuilder(context, client, cliqPath) {
  const document = vscode.window.activeTextEditor?.document;
  if (!document || document.languageId !== 'cliq') {
    vscode.window.showInformationMessage('CLIQ: open a .cliq file first.');
    return undefined;
  }
  const key = document.uri.toString();
  const open = panels.get(key);
  if (open) {
    open.panel.reveal(undefined, true);
    return open;
  }
  const server = await client();
  if (!server) {
    vscode.window.showWarningMessage('CLIQ: the circuit builder needs the language server. Install CLIQ (https://cliqlang.org/#install) or set "cliq.server.path", and keep "cliq.server.enabled" on.');
    return undefined;
  }
  try {
    await server.sendRequest('cliq/palette');
  } catch (err) {
    vscode.window.showWarningMessage(tooOld(err) ? TOO_OLD : plain(`CLIQ: the language server did not answer: ${err.message}`));
    return undefined;
  }
  // asked twice while the server was answering
  if (!panels.has(key)) panels.set(key, createPanel(context, client, cliqPath, document));
  return panels.get(key);
}

function createPanel(context, client, cliqPath, first) {
  const uri = first.uri;
  const key = uri.toString();
  const dist = vscode.Uri.joinPath(context.extensionUri, 'dist', 'webview');
  const panel = vscode.window.createWebviewPanel(
    'cliq.builder', `Circuit: ${path.basename(first.fileName)}`,
    { viewColumn: vscode.ViewColumn.Beside, preserveFocus: true },
    // retained: undo shows the text editor for a moment, which may hide the panel
    { enableScripts: true, retainContextWhenHidden: true, localResourceRoots: [dist] },
  );
  const mark = vscode.window.createTextEditorDecorationType({ isWholeLine: true, backgroundColor: new vscode.ThemeColor('editor.rangeHighlightBackground') });
  const disposables = [mark];
  let step = null;      // the builder's slider
  let marked = null;    // the line of the selected gate, 1-based
  let timer, child, runs = 0, disposed = false;
  let undoing = Promise.resolve();
  const seen = new Set(); // the kinds of messages the page has sent, for the tests
  let ready;
  const loaded = new Promise((resolve) => { ready = resolve; });

  const post = (message) => { if (!disposed) panel.webview.postMessage(message); };
  // a document whose tab was closed is dropped after a while: it is opened again when needed
  const doc = async () => vscode.workspace.textDocuments.find((d) => d.uri.toString() === key && !d.isClosed)
    ?? vscode.workspace.openTextDocument(uri);
  const editors = () => vscode.window.visibleTextEditors.filter((e) => e.document.uri.toString() === key);

  /** A request of the language server about this document; a failure comes back as `{ok:false}`. */
  async function ask(method, params = {}) {
    try {
      await doc();
      const server = await client();
      if (!server) return { ok: false, error: 'the language server is not running (CLIQ: Restart Language Server)' };
      return await server.sendRequest(method, { textDocument: { uri: server.code2ProtocolConverter.asUri(uri) }, ...params });
    } catch (err) {
      return { ok: false, error: tooOld(err) ? TOO_OLD : err.message };
    }
  }

  function showMark() {
    for (const e of editors()) {
      const there = marked !== null && marked <= e.document.lineCount;
      const at = there ? new vscode.Range(marked - 1, 0, marked - 1, 0) : null;
      e.setDecorations(mark, at ? [at] : []);
      if (at) e.revealRange(at, vscode.TextEditorRevealType.InCenterIfOutsideViewport);
    }
  }

  // ---- results: what `cliq --json` prints for the text up to the slider -------------------------
  function scheduleRun() {
    clearTimeout(timer);
    runs++;
    child?.kill();
    timer = setTimeout(run, 300);
  }

  async function run() {
    const mine = ++runs;
    const current = () => !disposed && mine === runs;
    const d = await ask('cliq/diagram');
    if (!current()) return;
    if (!d.ok) return post({ type: 'results', note: 'No results: fix the error first.' });
    if (!d.qubits) return post({ type: 'results', note: 'No results yet: the circuit is empty.' });
    if (d.qubits > LIVE_QUBITS) return post({ type: 'results', note: `Above ${LIVE_QUBITS} qubits the panel does not run the circuit by itself: use "CLIQ: Run with Backend...".` });
    const at = stepOf(step, d);
    let text = (await doc()).getText();
    if (at !== null) {
      const cut = await ask('cliq/diagramPrefix', { at });
      if (!current()) return;
      if (!cut.ok) return post({ type: 'results', note: `No results after step ${at}: ${cut.error}` });
      text = cut.text;
    }
    let dir;
    try {
      dir = await fs.promises.mkdtemp(path.join(os.tmpdir(), 'cliq-builder-'));
      const file = path.join(dir, 'circuit.cliq');
      await fs.promises.writeFile(file, besideFile(text, path.dirname(uri.fsPath)));
      const extra = vscode.workspace.getConfiguration('cliq.run').get('extraArgs', []);
      const out = await new Promise((resolve, reject) => {
        child = execFile(cliqPath(), runArgs(file, extra), { env: { ...process.env, CLIQ_COLOR: 'never' }, maxBuffer: 1 << 26, timeout: 20000 },
          (err, stdout, stderr) => (err ? reject(new Error((stderr || err.message).trim().split('\n')[0])) : resolve(stdout)));
      });
      if (current()) post({ type: 'results', step: at, steps: d.steps, ...outcomes(JSON.parse(out)) });
    } catch (err) {
      // eslint-disable-next-line no-control-regex
      if (current()) post({ type: 'results', note: `No results: ${String(err.message).replace(/\u001b\[[\d;]*m/g, '')}` });
    } finally {
      if (dir) await fs.promises.rm(dir, { recursive: true, force: true }).catch(() => {});
    }
  }

  // ---- what the page asks for -------------------------------------------------------------------
  async function apply({ before, textEdit }) {
    const document = await doc();
    if (document.getText() !== before) throw new Error('the text changed meanwhile: try again');
    const change = new vscode.WorkspaceEdit();
    change.replace(uri, range(textEdit.range), textEdit.newText);
    if (!await vscode.workspace.applyEdit(change)) throw new Error('VS Code could not change the file (is it read-only?)');
    return { text: document.getText() };
  }

  const answers = {
    describe: () => ask('cliq/diagram'),
    // the server answers for the document: refuse when the page was looking at another text
    edit: async ({ text, edit }) => ((await doc()).getText() === text
      ? ask('cliq/diagramEdit', { edit })
      : { ok: false, error: 'the text changed meanwhile: try again' }),
    palette: async () => {
      const list = await (await client())?.sendRequest('cliq/palette');
      return list ?? [];
    },
    apply,
  };

  // VS Code's undo acts on the focused text editor, so the file is shown, undone, and the panel returns
  function history(command) {
    undoing = undoing.then(async () => {
      const column = editors()[0]?.viewColumn ?? vscode.ViewColumn.One;
      await vscode.window.showTextDocument(await doc(), { viewColumn: column, preserveFocus: false });
      await vscode.commands.executeCommand(command);
      if (!disposed) panel.reveal(undefined, false);
    }).catch((err) => { vscode.window.showWarningMessage(plain(`CLIQ: could not ${command}: ${err.message}`)); });
    return undoing;
  }

  /** One message of the page. Resolves to the answer of a request. */
  async function handle(message) {
    seen.add(message.type);
    switch (message.type) {
      case 'ready':
        post({ type: 'text', text: (await doc()).getText(), line: editors()[0] ? editors()[0].selection.active.line + 1 : null });
        scheduleRun();
        ready();
        return undefined;
      case 'request': {
        seen.add(message.method);
        try {
          const result = await answers[message.method](message.args ?? {});
          post({ type: 'reply', id: message.id, result });
          return result;
        } catch (err) {
          post({ type: 'reply', id: message.id, error: err.message });
          vscode.window.showWarningMessage(plain(`CLIQ: ${err.message}`));
          return { ok: false, error: err.message };
        }
      }
      case 'reveal':
        marked = Number.isInteger(message.line) ? message.line : null;
        showMark();
        return undefined;
      case 'step':
        step = Number.isInteger(message.at) ? message.at : null;
        scheduleRun();
        return undefined;
      case 'undo':
      case 'redo':
        return history(message.type);
      default:
        return undefined;
    }
  }

  disposables.push(
    panel.webview.onDidReceiveMessage(handle),
    vscode.workspace.onDidChangeTextDocument((e) => {
      if (e.document.uri.toString() !== key || !e.contentChanges.length) return;
      post({ type: 'text', text: e.document.getText() });
      scheduleRun();
    }),
    vscode.window.onDidChangeTextEditorSelection((e) => {
      if (e.textEditor.document.uri.toString() === key) post({ type: 'cursor', line: e.selections[0].active.line + 1 });
    }),
    vscode.window.onDidChangeVisibleTextEditors(showMark),
    vscode.workspace.onDidChangeConfiguration((e) => {
      if (e.affectsConfiguration('cliq.run')) scheduleRun();
    }),
  );
  panel.onDidDispose(() => {
    disposed = true;
    clearTimeout(timer);
    child?.kill();
    panels.delete(key);
    for (const d of disposables) d.dispose();
  });

  const src = (name) => String(panel.webview.asWebviewUri(vscode.Uri.joinPath(dist, name)));
  panel.webview.html = pageHtml({ csp: panel.webview.cspSource, script: src('main.js'), styles: [src('builder.css'), src('panel.css')] });
  return { panel, handle, loaded, seen };
}

module.exports = { openBuilder };
