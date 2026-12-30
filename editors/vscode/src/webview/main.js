// The page of the circuit builder panel: the builder's host, over messages with the extension.
// Circuit text only ever reaches the page as textContent (builder.js has the same rule).
import { createBuilder } from './builder.js';

const vscode = acquireVsCodeApi(); // eslint-disable-line no-undef
let text = null;
let builder = null;
let next = 0;
let timer;
const waiting = new Map();

const call = (method, args) => new Promise((resolve, reject) => {
  const id = ++next;
  waiting.set(id, { resolve, reject });
  vscode.postMessage({ type: 'request', id, method, args });
});

function start() {
  builder = createBuilder(document.getElementById('builder'), {
    getText: () => text,
    setText: async (_, { textEdit }) => { text = (await call('apply', { before: text, textEdit })).text; },
    describe: () => call('describe'),
    edit: (current, edit) => call('edit', { text: current, edit }),
    palette: () => call('palette'),
    revealLine: (line) => vscode.postMessage({ type: 'reveal', line }),
    showStep: (at) => vscode.postMessage({ type: 'step', at }),
    undo: () => vscode.postMessage({ type: 'undo' }),
    redo: () => vscode.postMessage({ type: 'redo' }),
  });
}

const el = (tag, textContent, className) => Object.assign(document.createElement(tag), { textContent, className: className ?? '' });

function results(r) {
  const nodes = [el('h2', 'Results')];
  if (r.note) nodes.push(el('p', r.note, 'note'));
  else {
    const upTo = r.step === null ? '' : `After step ${r.step} of ${r.steps}. `;
    const some = r.total > r.rows.length ? `Top ${r.rows.length} of ${r.total} outcomes. ` : '';
    nodes.push(el('p', `${upTo}${some}${r.qubits} qubit${r.qubits === 1 ? '' : 's'}, ${r.order}.`, 'note'));
    if (r.measured.length) nodes.push(el('p', `Measured in this run: ${r.measured.join(', ')}`, 'note'));
    const table = el('table', '');
    for (const { bits, p } of r.rows) {
      const bar = document.createElement('meter');
      bar.max = 1;
      bar.value = p;
      bar.setAttribute('aria-hidden', 'true');
      const row = document.createElement('tr');
      const cell = el('td', '');
      cell.append(bar);
      row.append(el('th', `|${bits}⟩`), cell, el('td', `${(p * 100).toFixed(1)}%`, 'p'));
      table.append(row);
    }
    nodes.push(table);
  }
  document.getElementById('results').replaceChildren(...nodes);
}

// After VS Code's undo the panel is focused but no control in it is: the keys must still work.
window.addEventListener('keydown', (e) => {
  const key = e.key.toLowerCase();
  if (e.target !== document.body && e.target !== document.documentElement) return; // builder.js has it
  if (!(e.ctrlKey || e.metaKey) || (key !== 'z' && key !== 'y')) return;
  e.preventDefault();
  vscode.postMessage({ type: key === 'y' || e.shiftKey ? 'redo' : 'undo' });
});

window.addEventListener('message', ({ data }) => {
  if (data.type === 'reply') {
    const call_ = waiting.get(data.id);
    waiting.delete(data.id);
    if (data.error) call_?.reject(new Error(data.error));
    else call_?.resolve(data.result);
  } else if (data.type === 'text') {
    if (data.line !== undefined) setTimeout(() => builder?.highlightLine(data.line), 0);
    if (data.text === text) return;
    text = data.text;
    if (!builder) return start();
    clearTimeout(timer);
    timer = setTimeout(() => builder.refresh(), 250);
  } else if (data.type === 'cursor') builder?.highlightLine(data.line);
  else if (data.type === 'results') results(data);
});

vscode.postMessage({ type: 'ready' });
