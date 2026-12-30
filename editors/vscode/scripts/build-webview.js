'use strict';
// Puts the circuit builder's page files into dist/webview. builder.js and builder.css are the
// playground's own (editors/playground/web): they are copied when the extension is built, never kept
// here, so there is one source.
const fs = require('node:fs');
const path = require('node:path');

const root = path.resolve(__dirname, '..');
const out = path.join(root, 'dist', 'webview');
const files = [
  path.join(root, '..', 'playground', 'web', 'builder.js'),
  path.join(root, '..', 'playground', 'web', 'builder.css'),
  path.join(root, 'src', 'webview', 'main.js'),
  path.join(root, 'src', 'webview', 'panel.css'),
];
fs.mkdirSync(out, { recursive: true });
for (const f of files) fs.copyFileSync(f, path.join(out, path.basename(f)));
